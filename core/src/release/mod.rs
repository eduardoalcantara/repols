//! Release local: pasta comum, PATH do usuário e o script do repositório.

use std::fs;
use std::io::{self, IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::config::{plain_path, Config};
use crate::managed::ManagedFile;

pub struct Request<'a> {
    pub target: Option<&'a str>,
    pub path: Option<&'a str>,
    pub path_flag: bool,
    pub quiet: bool,
    pub color: bool,
    pub config_path: &'a Path,
    /// Pasta de trabalho. `None` usa o diretório atual do processo.
    pub cwd: Option<&'a Path>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    Done,
    Help,
    List(Vec<PathBuf>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReleaseError {
    pub message: String,
    pub prompt: Option<String>,
}

impl ReleaseError {
    pub fn simple(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            prompt: None,
        }
    }

    pub fn with_prompt(message: impl Into<String>, prompt: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            prompt: Some(prompt.into()),
        }
    }
}

impl std::ops::Deref for ReleaseError {
    type Target = str;
    fn deref(&self) -> &str {
        &self.message
    }
}

impl std::fmt::Display for ReleaseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl std::error::Error for ReleaseError {}

impl From<String> for ReleaseError {
    fn from(s: String) -> Self {
        Self::simple(s)
    }
}

impl From<&str> for ReleaseError {
    fn from(s: &str) -> Self {
        Self::simple(s)
    }
}

pub(crate) trait UserPath {
    fn contains(&self, dir: &Path) -> bool;
    fn add(&self, dir: &Path) -> Result<bool, String>;
}

struct LivePath;

impl UserPath for LivePath {
    fn contains(&self, dir: &Path) -> bool {
        crate::bootstrap::user_path_contains(dir)
    }

    fn add(&self, dir: &Path) -> Result<bool, String> {
        crate::bootstrap::ensure_user_path(dir)
    }
}

pub fn run(req: Request<'_>) -> Result<Outcome, ReleaseError> {
    run_with(req, &LivePath)
}

pub(crate) fn run_with(req: Request<'_>, path_ctl: &dyn UserPath) -> Result<Outcome, ReleaseError> {
    let mut config = Config::load_from(req.config_path)?;
    if req.path_flag && req.target.is_none() {
        set_path(&mut config, &req, path_ctl, true)?;
        return Ok(Outcome::Done);
    }
    let cwd = cwd_of(&req)?;
    let repo = if let Some(target) = req.target {
        plain_path(crate::view::resolve_in(target, &config.repos, &cwd)?)
    } else if let Some(repo) = crate::view::repo_from_folder(&cwd, &config.repos) {
        plain_path(repo)
    } else {
        return outside_without_repo(&config, &req, path_ctl).map_err(ReleaseError::from);
    };
    let shown = repo
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("")
        .to_string();
    require_managed(&repo, &shown)?;
    let script = script_path(&repo);
    if !script.is_file() {
        return Err(ReleaseError::with_prompt(
            crate::text::release_script_missing(&script.display().to_string()),
            crate::text::release_prompt(&shown),
        ));
    }
    if req.path_flag {
        set_path(&mut config, &req, path_ctl, true)?;
        config = Config::load_from(req.config_path)?;
    } else if config.release_path.is_none() {
        set_path(&mut config, &req, path_ctl, true)?;
        config = Config::load_from(req.config_path)?;
    }
    let dest = config
        .release_path
        .clone()
        .ok_or_else(|| crate::text::release_path_missing().to_string())?;
    let dest = plain_path(dest);
    let path_denied = ensure_ready(&dest, path_ctl)?;
    let code = run_script(&repo, &script, &dest, req.quiet)?;
    config = Config::load_from(req.config_path)?;
    config.mark_released(&repo);
    config.save_to(req.config_path)?;
    if code != 0 {
        if path_denied {
            crate::render::begin_body();
            println!("{}", crate::text::release_path_denied(&dest.display().to_string()));
        }
        let message = crate::text::release_failed(&shown, code);
        return if is_skeleton(&script) {
            Err(ReleaseError::with_prompt(message, crate::text::release_prompt(&shown)))
        } else {
            Err(ReleaseError::simple(message))
        };
    }
    crate::render::begin_body();
    println!("{}", crate::text::release_ok(&shown));
    if path_denied {
        println!("{}", crate::text::release_path_denied(&dest.display().to_string()));
    }
    Ok(Outcome::Done)
}

fn cwd_of(req: &Request<'_>) -> Result<PathBuf, String> {
    if let Some(cwd) = req.cwd {
        return Ok(cwd.to_path_buf());
    }
    std::env::current_dir().map_err(|e| e.to_string())
}

fn outside_without_repo(config: &Config, req: &Request<'_>, path_ctl: &dyn UserPath) -> Result<Outcome, String> {
    let released = config.released_repos();
    if !released.is_empty() {
        return Ok(Outcome::List(released));
    }
    if config.release_path.is_none() {
        let mut config = config.clone();
        set_path(&mut config, req, path_ctl, true)?;
        return Ok(Outcome::Done);
    }
    Ok(Outcome::Help)
}

fn set_path(config: &mut Config, req: &Request<'_>, path_ctl: &dyn UserPath, announce_saved: bool) -> Result<(), String> {
    let folder = match req.path.map(str::trim).filter(|text| !text.is_empty()) {
        Some(path) => PathBuf::from(path),
        None => {
            let interactive = io::stdout().is_terminal() && io::stdin().is_terminal() && !req.quiet;
            if !interactive {
                return Err(crate::text::release_path_missing().to_string());
            }
            ask_path(req.color)?
        }
    };
    fs::create_dir_all(&folder).map_err(|e| crate::text::release_path_failed(&folder.display().to_string(), &e.to_string()))?;
    let folder = plain_path(folder);
    config.release_path = Some(folder.clone());
    config.save_to(req.config_path)?;
    if announce_saved {
        crate::render::begin_body();
        println!("{}", crate::text::release_path_saved());
    }
    match path_ctl.add(&folder) {
        Ok(true) => println!("{}", crate::text::release_path_added(&folder.display().to_string())),
        Ok(false) => println!("{}", crate::text::release_path_already(&folder.display().to_string())),
        Err(_) => println!("{}", crate::text::release_path_denied(&folder.display().to_string())),
    }
    Ok(())
}

fn ensure_ready(dest: &Path, path_ctl: &dyn UserPath) -> Result<bool, String> {
    let on_disk = dest.is_dir();
    let on_path = path_ctl.contains(dest);
    if on_disk && on_path {
        return Ok(false);
    }
    if !on_disk {
        println!("{}", crate::text::release_path_missing_disk(&dest.display().to_string()));
        fs::create_dir_all(dest).map_err(|e| crate::text::release_path_failed(&dest.display().to_string(), &e.to_string()))?;
    }
    if !on_path {
        println!("{}", crate::text::release_path_off_path(&dest.display().to_string()));
        return Ok(path_ctl.add(dest).is_err());
    }
    Ok(false)
}

fn require_managed(repo: &Path, shown: &str) -> Result<(), String> {
    let marker = repo.join(".managed-repo");
    if !marker.is_file() {
        return Err(crate::text::no_match(shown));
    }
    ManagedFile::read(&marker).map_err(|e| e.to_string())?;
    Ok(())
}

fn is_skeleton(script: &Path) -> bool {
    if let Ok(content) = fs::read_to_string(script) {
        content.contains("this repository has not filled core/scripts/release")
    } else {
        false
    }
}

fn script_path(repo: &Path) -> PathBuf {
    let name = if cfg!(windows) { "release.ps1" } else { "release.sh" };
    repo.join("core").join("scripts").join(name)
}

fn run_script(repo: &Path, script: &Path, dest: &Path, quiet: bool) -> Result<i32, String> {
    let mut command = if cfg!(windows) {
        let mut command = Command::new("powershell");
        command.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-File"]);
        command.arg(script);
        command
    } else {
        let mut command = Command::new("bash");
        command.arg(script);
        command
    };
    command.current_dir(repo);
    command.arg("--local-dest").arg(dest);
    if quiet {
        command.arg("--quiet");
    }
    let status = command
        .status()
        .map_err(|e| crate::text::could_not_start(&script.display().to_string(), &e.to_string()))?;
    Ok(status.code().unwrap_or(1))
}

fn ask_path(color: bool) -> Result<PathBuf, String> {
    crate::render::leading_blank();
    print!("{}", paint_question(crate::text::release_path_prompt(), color));
    io::stdout().flush().map_err(|e| crate::text::read_answer(&e.to_string()))?;
    let mut line = String::new();
    io::stdin()
        .read_line(&mut line)
        .map_err(|e| crate::text::read_answer(&e.to_string()))?;
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return Err(crate::text::release_path_missing().to_string());
    }
    Ok(PathBuf::from(trimmed))
}

fn paint_question(text: &str, color: bool) -> String {
    if !color {
        return text.to_string();
    }
    format!("\u{1b}[97m{text}\u{1b}[0m")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::fs;

    struct FakePath {
        present: Cell<bool>,
        deny: bool,
    }

    impl FakePath {
        fn ready() -> Self {
            Self { present: Cell::new(true), deny: false }
        }

        fn missing() -> Self {
            Self { present: Cell::new(false), deny: false }
        }

        fn denied() -> Self {
            Self { present: Cell::new(false), deny: true }
        }
    }

    impl UserPath for FakePath {
        fn contains(&self, _dir: &Path) -> bool {
            self.present.get()
        }

        fn add(&self, _dir: &Path) -> Result<bool, String> {
            if self.deny {
                return Err("denied".into());
            }
            if self.present.get() {
                return Ok(false);
            }
            self.present.set(true);
            Ok(true)
        }
    }

    fn managed(dir: &Path, template: bool) {
        let version = if template { "template_version = \"1.2.0\"\n" } else { "" };
        fs::write(
            dir.join(".managed-repo"),
            format!("version = \"0.5.0\"\nrules = \"x\"\n\n[data]\n{version}"),
        )
        .unwrap();
    }

    fn write_script(repo: &Path, body_ok: bool) {
        let dir = repo.join("core").join("scripts");
        fs::create_dir_all(&dir).unwrap();
        if cfg!(windows) {
            let code = if body_ok { "0" } else { "7" };
            fs::write(
                dir.join("release.ps1"),
                format!(
                    "$dest = $null\nfor ($i = 0; $i -lt $args.Count; $i++) {{\n  if ($args[$i] -eq '--local-dest' -and $i + 1 -lt $args.Count) {{ $dest = $args[$i + 1] }}\n}}\nSet-Content -LiteralPath (Join-Path (Get-Location) 'got.txt') -Value $dest\nexit {code}\n"
                ),
            )
            .unwrap();
        } else {
            let code = if body_ok { "0" } else { "7" };
            fs::write(
                dir.join("release.sh"),
                format!(
                    "#!/usr/bin/env bash\ndest=\"\"\nwhile [[ $# -gt 0 ]]; do\n  case \"$1\" in\n    --local-dest) dest=\"$2\"; shift 2 ;;\n    *) shift ;;\n  esac\ndone\nprintf '%s\\n' \"$dest\" > got.txt\nexit {code}\n"
                ),
            )
            .unwrap();
        }
    }

    fn req<'a>(config_path: &'a Path, target: Option<&'a str>, path: Option<&'a str>, path_flag: bool, quiet: bool) -> Request<'a> {
        Request { target, path, path_flag, quiet, color: false, config_path, cwd: None }
    }

    fn req_cwd<'a>(
        config_path: &'a Path,
        target: Option<&'a str>,
        path: Option<&'a str>,
        path_flag: bool,
        quiet: bool,
        cwd: &'a Path,
    ) -> Request<'a> {
        Request { target, path, path_flag, quiet, color: false, config_path, cwd: Some(cwd) }
    }

    fn setup() -> (tempfile::TempDir, PathBuf, PathBuf, PathBuf) {
        let root = tempfile::tempdir().unwrap();
        let repo = root.path().join("repo");
        let dest = root.path().join("cli");
        fs::create_dir_all(&repo).unwrap();
        managed(&repo, true);
        write_script(&repo, true);
        let config_path = root.path().join("repols.json");
        let mut config = Config::default();
        config.add(repo.clone());
        config.save_to(&config_path).unwrap();
        (root, repo, dest, config_path)
    }

    #[test]
    fn path_is_saved_without_running_the_script() {
        let (_root, repo, dest, config_path) = setup();
        let dest_text = dest.to_str().unwrap();
        assert_eq!(
            run_with(req(&config_path, None, Some(dest_text), true, true), &FakePath::missing()).unwrap(),
            Outcome::Done
        );
        let loaded = Config::load_from(&config_path).unwrap();
        assert_eq!(loaded.release_path.as_deref(), Some(dest.as_path()));
        assert!(dest.is_dir());
        assert!(!repo.join("got.txt").is_file());
    }

    #[test]
    fn quiet_without_path_stops() {
        let (_root, _repo, _dest, config_path) = setup();
        let err = run_with(req(&config_path, Some("repo"), None, false, true), &FakePath::ready()).unwrap_err();
        assert!(err.contains("--path"));
    }

    #[test]
    fn unmanaged_repo_is_refused() {
        let (_root, _repo, dest, config_path) = setup();
        let mut config = Config::load_from(&config_path).unwrap();
        config.release_path = Some(dest);
        config.save_to(&config_path).unwrap();
        let err = run_with(req(&config_path, Some("other"), None, false, true), &FakePath::ready()).unwrap_err();
        assert!(err.contains("other") || err.contains("match") || err.contains("corresponde"));
    }

    #[test]
    fn repo_without_template_runs_when_script_exists() {
        let (_root, repo, dest, config_path) = setup();
        managed(&repo, false);
        let mut config = Config::load_from(&config_path).unwrap();
        config.release_path = Some(dest);
        config.save_to(&config_path).unwrap();
        assert_eq!(
            run_with(req(&config_path, Some("repo"), None, false, true), &FakePath::ready()).unwrap(),
            Outcome::Done
        );
    }

    #[test]
    fn missing_script_is_refused() {
        let (_root, repo, dest, config_path) = setup();
        let script = script_path(&repo);
        fs::remove_file(&script).unwrap();
        let mut config = Config::load_from(&config_path).unwrap();
        config.release_path = Some(dest);
        config.save_to(&config_path).unwrap();
        let err = run_with(req(&config_path, Some("repo"), None, false, true), &FakePath::ready()).unwrap_err();
        assert!(err.contains("release.ps1") || err.contains("release.sh"));
        assert!(err.prompt.is_some());
        assert!(err.prompt.as_ref().unwrap().contains("core/scripts/release"));
    }

    #[test]
    fn skeleton_script_failure_shows_prompt() {
        let (_root, repo, dest, config_path) = setup();
        let script = script_path(&repo);
        let skeleton_body = if cfg!(windows) {
            "Write-Host 'Release path'\n[Console]::Error.WriteLine('FAIL: this repository has not filled core/scripts/release.ps1')\nexit 1\n"
        } else {
            "echo 'Release path'\necho 'FAIL: this repository has not filled core/scripts/release.sh' >&2\nexit 1\n"
        };
        fs::write(&script, skeleton_body).unwrap();
        let mut config = Config::load_from(&config_path).unwrap();
        config.release_path = Some(dest);
        config.save_to(&config_path).unwrap();
        let err = run_with(req(&config_path, Some("repo"), None, false, true), &FakePath::ready()).unwrap_err();
        assert!(err.prompt.is_some());
        assert!(err.prompt.as_ref().unwrap().contains("core/scripts/release"));
    }

    #[test]
    fn script_receives_local_dest_and_zero_is_success() {
        let (_root, repo, dest, config_path) = setup();
        fs::create_dir_all(&dest).unwrap();
        let mut config = Config::load_from(&config_path).unwrap();
        config.release_path = Some(dest.clone());
        config.save_to(&config_path).unwrap();
        run_with(req(&config_path, Some("repo"), None, false, true), &FakePath::ready()).unwrap();
        let loaded = Config::load_from(&config_path).unwrap();
        assert_eq!(loaded.released_repos().len(), 1);
        let got = fs::read_to_string(repo.join("got.txt")).unwrap();
        assert!(got.contains(dest.to_str().unwrap()) || plain_path(PathBuf::from(got.trim())) == plain_path(dest));
    }

    #[test]
    fn nonzero_exit_fails() {
        let (_root, repo, dest, config_path) = setup();
        write_script(&repo, false);
        fs::create_dir_all(&dest).unwrap();
        let mut config = Config::load_from(&config_path).unwrap();
        config.release_path = Some(dest);
        config.save_to(&config_path).unwrap();
        let err = run_with(req(&config_path, Some("repo"), None, false, true), &FakePath::ready()).unwrap_err();
        assert!(err.contains('7'));
    }

    #[test]
    fn missing_folder_is_recreated() {
        let (_root, repo, dest, config_path) = setup();
        let mut config = Config::load_from(&config_path).unwrap();
        config.release_path = Some(dest.clone());
        config.save_to(&config_path).unwrap();
        assert!(!dest.exists());
        run_with(req(&config_path, Some("repo"), None, false, true), &FakePath::ready()).unwrap();
        assert!(dest.is_dir());
        assert!(repo.join("got.txt").is_file());
    }

    #[test]
    fn denied_path_still_runs_the_script() {
        let (_root, repo, dest, config_path) = setup();
        fs::create_dir_all(&dest).unwrap();
        let mut config = Config::load_from(&config_path).unwrap();
        config.release_path = Some(dest);
        config.save_to(&config_path).unwrap();
        run_with(req(&config_path, Some("repo"), None, false, true), &FakePath::denied()).unwrap();
        assert!(repo.join("got.txt").is_file());
    }

    #[test]
    fn omitted_target_inside_the_repo_runs_the_script() {
        let (root, repo, dest, config_path) = setup();
        fs::create_dir_all(&dest).unwrap();
        let mut config = Config::load_from(&config_path).unwrap();
        config.release_path = Some(dest);
        config.save_to(&config_path).unwrap();
        let nested = repo.join("core");
        run_with(req_cwd(&config_path, None, None, false, true, &nested), &FakePath::ready()).unwrap();
        assert!(repo.join("got.txt").is_file());
        fs::remove_file(repo.join("got.txt")).unwrap();
        run_with(req_cwd(&config_path, Some("."), None, false, true, &nested), &FakePath::ready()).unwrap();
        assert!(repo.join("got.txt").is_file());
        let _ = root;
    }

    #[test]
    fn omitted_target_outside_lists_repos_that_already_released() {
        let (root, repo, dest, config_path) = setup();
        fs::create_dir_all(&dest).unwrap();
        let mut config = Config::load_from(&config_path).unwrap();
        config.release_path = Some(dest);
        config.save_to(&config_path).unwrap();
        run_with(req(&config_path, Some("repo"), None, false, true), &FakePath::ready()).unwrap();
        let outside = root.path().join("outside");
        fs::create_dir_all(&outside).unwrap();
        let outcome = run_with(req_cwd(&config_path, None, None, false, true, &outside), &FakePath::ready()).unwrap();
        match outcome {
            Outcome::List(paths) => {
                assert_eq!(paths.len(), 1);
                assert!(crate::config::same_path(&paths[0], &repo));
            }
            other => panic!("lista esperada, veio {other:?}"),
        }
    }

    #[test]
    fn omitted_target_outside_without_release_asks_for_path_when_quiet() {
        let (root, _repo, _dest, config_path) = setup();
        let outside = root.path().join("outside");
        fs::create_dir_all(&outside).unwrap();
        let err = run_with(req_cwd(&config_path, None, None, false, true, &outside), &FakePath::ready()).unwrap_err();
        assert!(err.contains("--path"));
    }

    #[test]
    fn omitted_target_outside_with_path_and_no_release_shows_help() {
        let (root, _repo, dest, config_path) = setup();
        let mut config = Config::load_from(&config_path).unwrap();
        config.release_path = Some(dest);
        config.save_to(&config_path).unwrap();
        let outside = root.path().join("outside");
        fs::create_dir_all(&outside).unwrap();
        let outcome = run_with(req_cwd(&config_path, None, None, false, true, &outside), &FakePath::ready()).unwrap();
        assert_eq!(outcome, Outcome::Help);
    }
}
