//! Instala o executável quando ainda não há `repols.json` ao lado nem config anterior.

use std::fs::{self, OpenOptions};
use std::io::{self, IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::config::Config;
use crate::menu;
use crate::template::{self, Download};
use crate::text::{self, en, pt_br};

const CONFIG_FILE: &str = "repols.json";
const PROFILE_START: &str = "# repols user path start";
const PROFILE_END: &str = "# repols user path end";

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct InstallDest {
    pub exe_dir: PathBuf,
    pub config_path: PathBuf,
}

/// Instala quando ainda não há config. `--install-path` dispensa a pergunta.
pub fn install_if_loose() -> Result<(), String> {
    let quiet = std::env::args().any(|arg| arg == "--quiet");
    let install_path = install_path_arg();
    let install_git = std::env::args().any(|arg| arg == "--install-git");
    ensure_installed_with(install_path.as_deref(), quiet, install_git)
}

pub fn ensure_installed(install_path: Option<&str>, quiet: bool) -> Result<(), String> {
    ensure_installed_with(install_path, quiet, false)
}

pub fn ensure_installed_with(install_path: Option<&str>, quiet: bool, install_git: bool) -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|error| both(&en::could_not_copy(&error.to_string()), &pt_br::could_not_copy(&error.to_string())))?;
    let platform = Config::platform_path();
    if already_installed(&exe, &platform) {
        if quiet && install_path.is_none() {
            require_process_path(&exe)?;
        }
        return Ok(());
    }
    if let Some(path) = install_path {
        let dest = dest_for_install_path(path)?;
        return install_to(&exe, &dest, &platform, quiet, install_git);
    }
    let interactive = io::stdout().is_terminal() && io::stdin().is_terminal() && !quiet;
    if !interactive {
        return Err(quiet_missing_message(&exe));
    }
    let dest = ask_dest()?;
    install_to(&exe, &dest, &platform, quiet, install_git)
}

fn install_path_arg() -> Option<String> {
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--install-path" {
            return args.next();
        }
        if let Some(value) = arg.strip_prefix("--install-path=") {
            return Some(value.to_string());
        }
    }
    None
}

fn already_installed(exe: &Path, platform: &Path) -> bool {
    if exe.parent().map(|dir| dir.join(CONFIG_FILE).is_file()).unwrap_or(false) {
        return true;
    }
    platform.is_file()
}

fn require_process_path(exe: &Path) -> Result<(), String> {
    let Some(dir) = exe.parent() else {
        return Ok(());
    };
    if process_path_contains(dir) {
        return Ok(());
    }
    let path = dir.display().to_string();
    Err(both(&en::quiet_path_missing(&path), &pt_br::quiet_path_missing(&path)))
}

fn quiet_missing_message(exe: &Path) -> String {
    if already_installed(exe, &Config::platform_path()) {
        let path = exe.parent().map(|dir| dir.display().to_string()).unwrap_or_default();
        both(&en::quiet_path_missing(&path), &pt_br::quiet_path_missing(&path))
    } else {
        both(en::QUIET_NOT_INSTALLED, pt_br::QUIET_NOT_INSTALLED)
    }
}

fn ask_dest() -> Result<InstallDest, String> {
    println!();
    println!("{}", both(en::INSTALL_WHERE, pt_br::INSTALL_WHERE));
    let actions = [
        both(en::EXIT, pt_br::EXIT),
        both(en::INSTALL_USER, pt_br::INSTALL_USER),
        both(en::INSTALL_OTHER, pt_br::INSTALL_OTHER),
    ];
    let labels: Vec<&str> = actions.iter().map(String::as_str).collect();
    match menu::ask_install(&labels, true)? {
        menu::InstallChoice::Exit => std::process::exit(0),
        menu::InstallChoice::User => user_dest(),
        menu::InstallChoice::Other => {
            print!("{}", both(en::INSTALL_PATH_PROMPT, pt_br::INSTALL_PATH_PROMPT));
            let _ = io::stdout().flush();
            let typed = read_line()?;
            dest_for_other(typed.trim())
        }
    }
}

fn user_dest() -> Result<InstallDest, String> {
    if cfg!(windows) {
        let dir = platform_dir()?;
        Ok(InstallDest {
            config_path: dir.join(CONFIG_FILE),
            exe_dir: dir,
        })
    } else {
        linux_user_dest()
    }
}

fn linux_user_dest() -> Result<InstallDest, String> {
    let exe_dir = linux_user_bin()?;
    let config_path = platform_dir()?.join(CONFIG_FILE);
    Ok(InstallDest { exe_dir, config_path })
}

fn dest_for_install_path(path: &str) -> Result<InstallDest, String> {
    let expanded = expand_home(path);
    if !cfg!(windows) {
        if let (Ok(chosen), Ok(dir)) = (normalize(&expanded), linux_user_bin()) {
            if let Ok(user_bin) = normalize(&dir) {
                if chosen == user_bin {
                    return linux_user_dest();
                }
            }
        }
    }
    dest_for_other(&expanded.display().to_string())
}

fn dest_for_other(path: &str) -> Result<InstallDest, String> {
    if path.is_empty() {
        return Err(both(en::INSTALL_PATH_REQUIRED, pt_br::INSTALL_PATH_REQUIRED));
    }
    let dir = PathBuf::from(path);
    if forbidden_folder(&dir) {
        let shown = dir.display().to_string();
        return Err(both(&en::install_forbidden(&shown), &pt_br::install_forbidden(&shown)));
    }
    Ok(InstallDest {
        config_path: dir.join(CONFIG_FILE),
        exe_dir: dir,
    })
}

fn install_to(exe: &Path, dest: &InstallDest, platform: &Path, quiet: bool, install_git: bool) -> Result<(), String> {
    if forbidden_folder(&dest.exe_dir) {
        let shown = dest.exe_dir.display().to_string();
        return Err(both(&en::install_forbidden(&shown), &pt_br::install_forbidden(&shown)));
    }
    fs::create_dir_all(&dest.exe_dir).map_err(|error| both(&en::could_not_copy(&error.to_string()), &pt_br::could_not_copy(&error.to_string())))?;
    if let Some(parent) = dest.config_path.parent() {
        fs::create_dir_all(parent).map_err(|error| both(&en::could_not_copy(&error.to_string()), &pt_br::could_not_copy(&error.to_string())))?;
    }
    let target = dest.exe_dir.join(exe_name(exe));
    if !same_file(exe, &target) {
        fs::copy(exe, &target).map_err(|error| both(&en::could_not_copy(&error.to_string()), &pt_br::could_not_copy(&error.to_string())))?;
    }
    say(&en::copied_to(&target.display().to_string()), &pt_br::copied_to(&target.display().to_string()));
    if !dest.config_path.is_file() {
        if dest.config_path != platform && platform.is_file() {
            fs::copy(platform, &dest.config_path).map_err(|error| both(&en::could_not_copy(&error.to_string()), &pt_br::could_not_copy(&error.to_string())))?;
        } else {
            Config::default().save_to(&dest.config_path)?;
            say(&en::config_created(&dest.config_path.display().to_string()), &pt_br::config_created(&dest.config_path.display().to_string()));
        }
    }
    Config::set_active_path(dest.config_path.clone());
    match ensure_user_path(&dest.exe_dir) {
        Ok(true) => say(en::NEW_TERMINAL, pt_br::NEW_TERMINAL),
        Ok(false) => {}
        Err(_) => {
            let path = dest.exe_dir.display().to_string();
            say(&en::add_path_yourself(&path), &pt_br::add_path_yourself(&path));
        }
    }
    offer_template(&dest.config_path, quiet, install_git);
    Ok(())
}

fn offer_template(config_path: &Path, quiet: bool, install_git: bool) {
    let config = Config::load_from(config_path).unwrap_or_default();
    if config.template.is_some() {
        return;
    }
    let home = template::beside_config(config_path);
    let interactive = io::stdout().is_terminal() && io::stdin().is_terminal() && !quiet;
    match git_ask(template::git_on_path(), home.is_dir(), quiet, interactive, install_git) {
        GitAsk::Download => finish_template(config_path, &home, template::download_into(&home)),
        GitAsk::SkipQuiet => finish_template(config_path, &home, Download::NoGit),
        GitAsk::Ask => match ask_install_git() {
            Ok(true) => install_then_download(config_path, &home),
            _ => {}
        },
        GitAsk::Install => install_then_download(config_path, &home),
    }
}

fn install_then_download(config_path: &Path, home: &Path) {
    match crate::git_setup::install_git() {
        Ok(_) => finish_template(config_path, home, template::download_into(home)),
        Err(_) => finish_template(config_path, home, Download::NoGit),
    }
}

fn finish_template(config_path: &Path, home: &Path, download: Download) {
    match &download {
        Download::Present => {}
        Download::Cloned => {
            let path = home.display().to_string();
            say(&en::template_downloaded(&path), &pt_br::template_downloaded(&path));
        }
        Download::NoGit => {
            say(en::NO_GIT_TEMPLATES, pt_br::NO_GIT_TEMPLATES);
            say(en::TEMPLATE_TRY_LATER, pt_br::TEMPLATE_TRY_LATER);
        }
        Download::Failed(error) => {
            say(&en::template_download_failed(error), &pt_br::template_download_failed(error));
            say(en::TEMPLATE_TRY_LATER, pt_br::TEMPLATE_TRY_LATER);
        }
    }
    if matches!(download, Download::Present | Download::Cloned) {
        if let Ok(mut config) = Config::load_from(config_path) {
            config.set_template(home);
            let _ = config.save_to(config_path);
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum GitAsk {
    Download,
    Ask,
    Install,
    SkipQuiet,
}

fn git_ask(git_on_path: bool, template_beside: bool, quiet: bool, interactive: bool, install_git: bool) -> GitAsk {
    if template_beside || git_on_path {
        GitAsk::Download
    } else if install_git {
        GitAsk::Install
    } else if quiet || !interactive {
        GitAsk::SkipQuiet
    } else {
        GitAsk::Ask
    }
}

fn ask_install_git() -> Result<bool, String> {
    println!();
    println!("{}", both(en::INSTALL_GIT_QUESTION, pt_br::INSTALL_GIT_QUESTION));
    let actions = [
        both(en::EXIT, pt_br::EXIT),
        both(en::NO, pt_br::NO),
        both(en::YES, pt_br::YES),
    ];
    let labels: Vec<&str> = actions.iter().map(String::as_str).collect();
    match menu::ask_yes_no_labels(&labels, true)? {
        menu::YesNo::Yes => Ok(true),
        menu::YesNo::No | menu::YesNo::Stop => Ok(false),
    }
}

/// `true` quando o nome da pasta, sem caixa, contém `download` ou `document`.
pub(crate) fn forbidden_folder(dir: &Path) -> bool {
    let Some(name) = dir.file_name().and_then(|name| name.to_str()) else {
        return false;
    };
    let lower = name.to_ascii_lowercase();
    lower.contains("download") || lower.contains("document")
}

pub(crate) fn process_path_contains(dir: &Path) -> bool {
    let Some(path) = std::env::var_os("PATH") else {
        return false;
    };
    let sep = if cfg!(windows) { ';' } else { ':' };
    std::env::split_paths(&path).any(|entry| same_dir(&entry, dir))
        || path.to_string_lossy().split(sep).any(|entry| !entry.is_empty() && same_dir(Path::new(entry), dir))
}

fn same_dir(left: &Path, right: &Path) -> bool {
    if left == right {
        return true;
    }
    match (normalize(left), normalize(right)) {
        (Ok(left), Ok(right)) => left == right,
        _ => {
            let left = left.to_string_lossy();
            let right = right.to_string_lossy();
            if cfg!(windows) {
                left.trim_end_matches(['\\', '/']).eq_ignore_ascii_case(right.trim_end_matches(['\\', '/']))
            } else {
                left.trim_end_matches('/') == right.trim_end_matches('/')
            }
        }
    }
}

fn normalize(path: &Path) -> Result<PathBuf, ()> {
    fs::canonicalize(path).map(crate::config::plain_path).map_err(|_| ())
}

fn expand_home(path: &str) -> PathBuf {
    if let Some(rest) = path.strip_prefix("~/").or_else(|| path.strip_prefix("~\\")) {
        if let Some(home) = dirs::home_dir() {
            return home.join(rest);
        }
    }
    if path == "~" {
        if let Some(home) = dirs::home_dir() {
            return home;
        }
    }
    PathBuf::from(path)
}

fn platform_dir() -> Result<PathBuf, String> {
    Config::platform_path()
        .parent()
        .map(Path::to_path_buf)
        .ok_or_else(|| both(&en::could_not_copy("the config folder was not found"), &pt_br::could_not_copy("a pasta de configuração não foi encontrada")))
}

fn linux_user_bin() -> Result<PathBuf, String> {
    dirs::home_dir()
        .map(|home| home.join(".local").join("bin"))
        .ok_or_else(|| both(&en::could_not_copy("the user folder was not found"), &pt_br::could_not_copy("a pasta do usuário não foi encontrada")))
}

fn exe_name(exe: &Path) -> std::ffi::OsString {
    exe.file_name().map(|name| name.to_os_string()).unwrap_or_else(|| {
        if cfg!(windows) {
            "repols.exe".into()
        } else {
            "repols".into()
        }
    })
}

fn same_file(left: &Path, right: &Path) -> bool {
    if left == right {
        return true;
    }
    match (fs::canonicalize(left), fs::canonicalize(right)) {
        (Ok(left), Ok(right)) => left == right,
        _ => false,
    }
}

fn read_line() -> Result<String, String> {
    let mut line = String::new();
    io::stdin().read_line(&mut line).map_err(|error| both(&en::could_not_copy(&error.to_string()), &pt_br::could_not_copy(&error.to_string())))?;
    Ok(line)
}

fn say(en: &str, pt: &str) {
    println!("{}", both(en, pt));
}

fn both(en: &str, pt: &str) -> String {
    format!("{en} / {pt}")
}

fn denied_message() -> String {
    if cfg!(windows) {
        both(en::PATH_DENIED_WINDOWS, pt_br::PATH_DENIED_WINDOWS)
    } else {
        both(en::PATH_DENIED_LINUX, pt_br::PATH_DENIED_LINUX)
    }
}

fn add_user_path(install_dir: &Path) -> Result<bool, String> {
    if cfg!(windows) {
        add_windows_path(install_dir)
    } else {
        add_profile_path(install_dir)
    }
}

/// `true` quando a pasta já está no PATH persistente do usuário.
pub(crate) fn user_path_contains(dir: &Path) -> bool {
    if cfg!(windows) {
        windows_user_path_contains(dir)
    } else {
        profile_contains(dir)
    }
}

/// Acrescenta a pasta no PATH do usuário. `Ok(true)` quando acrescentou, `Ok(false)` quando já estava.
/// `Err` quando a gravação foi recusada.
pub(crate) fn ensure_user_path(dir: &Path) -> Result<bool, String> {
    add_user_path(dir)
}

fn can_edit_profile() -> bool {
    let Some(profile) = profile_path() else {
        return false;
    };
    if profile.exists() {
        return OpenOptions::new().append(true).open(&profile).is_ok();
    }
    let Some(parent) = profile.parent() else {
        return false;
    };
    if !parent.is_dir() {
        return false;
    }
    let probe = parent.join(".repols-path-probe");
    match OpenOptions::new().write(true).create_new(true).open(&probe) {
        Ok(_) => fs::remove_file(&probe).is_ok(),
        Err(_) => false,
    }
}

fn profile_path() -> Option<PathBuf> {
    Some(dirs::home_dir()?.join(".profile"))
}

fn add_profile_path(install_dir: &Path) -> Result<bool, String> {
    if !can_edit_profile() {
        return Err(denied_message());
    }
    let Some(profile) = profile_path() else {
        return Err(denied_message());
    };
    let existing = if profile.is_file() {
        fs::read_to_string(&profile).map_err(|_| denied_message())?
    } else {
        String::new()
    };
    let dir = install_dir.display().to_string();
    let Some(next) = profile_with_dir(&existing, &dir) else {
        return Ok(false);
    };
    fs::write(&profile, next).map_err(|_| denied_message())?;
    Ok(true)
}

/// `None` quando a pasta já está no arquivo.
pub(crate) fn profile_with_dir(existing: &str, dir: &str) -> Option<String> {
    let export = format!("export PATH=\"{dir}:$PATH\"");
    if existing.lines().any(|line| line.trim() == export) {
        return None;
    }
    let mut text = existing.to_string();
    if !text.is_empty() && !text.ends_with('\n') {
        text.push('\n');
    }
    if !text.is_empty() {
        text.push('\n');
    }
    text.push_str(PROFILE_START);
    text.push('\n');
    text.push_str(&export);
    text.push('\n');
    text.push_str(PROFILE_END);
    text.push('\n');
    Some(text)
}

fn windows_user_path_contains(dir: &Path) -> bool {
    let script = r#"
$ErrorActionPreference = 'Stop'
$dir = $env:REPOLS_INSTALL_DIR
$cur = [Environment]::GetEnvironmentVariable('Path', 'User')
if (-not $cur) { $cur = '' }
$norm = $dir.TrimEnd('\')
foreach ($entry in ($cur -split ';')) {
  if ($entry -and ($entry.TrimEnd('\').Equals($norm, [System.StringComparison]::OrdinalIgnoreCase))) {
    Write-Output 'PRESENT'
    exit 0
  }
}
Write-Output 'ABSENT'
"#;
    match run_windows_script(script, dir, None) {
        Ok(text) => text.lines().any(|line| line.trim() == "PRESENT"),
        Err(_) => false,
    }
}

fn profile_contains(dir: &Path) -> bool {
    let Some(profile) = profile_path() else {
        return false;
    };
    let Ok(existing) = fs::read_to_string(&profile) else {
        return false;
    };
    let export = format!("export PATH=\"{}:$PATH\"", dir.display());
    existing.lines().any(|line| line.trim() == export)
}

fn add_windows_path(install_dir: &Path) -> Result<bool, String> {
    match windows_path_script(install_dir, true)? {
        WindowsPath::Denied => Err(denied_message()),
        WindowsPath::Present => Ok(false),
        WindowsPath::Added => Ok(true),
    }
}

enum WindowsPath {
    Denied,
    Present,
    Added,
}

fn windows_path_script(install_dir: &Path, write: bool) -> Result<WindowsPath, String> {
    let write_flag = if write { "1" } else { "0" };
    let script = r#"
$ErrorActionPreference = 'Stop'
$dir = $env:REPOLS_INSTALL_DIR
$write = $env:REPOLS_PATH_WRITE
try {
  $key = [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey('Environment', $true)
} catch {
  Write-Output 'DENIED'
  exit 0
}
if (-not $key) {
  Write-Output 'DENIED'
  exit 0
}
$key.Close()
if ($write -ne '1') {
  if ([Environment]::GetEnvironmentVariable('Path', 'User')) { }
  Write-Output 'PRESENT'
  exit 0
}
try {
  $cur = [Environment]::GetEnvironmentVariable('Path', 'User')
  if (-not $cur) { $cur = '' }
  $norm = $dir.TrimEnd('\')
  foreach ($entry in ($cur -split ';')) {
    if ($entry -and ($entry.TrimEnd('\').Equals($norm, [System.StringComparison]::OrdinalIgnoreCase))) {
      Write-Output 'PRESENT'
      exit 0
    }
  }
  if ($cur -and -not $cur.EndsWith(';')) { $cur = $cur + ';' }
  [Environment]::SetEnvironmentVariable('Path', ($cur + $dir), 'User')
  Write-Output 'ADDED'
} catch {
  Write-Output 'DENIED'
}
"#;
    let text = run_windows_script(script, install_dir, Some(write_flag)).unwrap_or_default();
    let token = text.lines().map(str::trim).find(|line| !line.is_empty()).unwrap_or("");
    Ok(match token {
        "ADDED" => WindowsPath::Added,
        "PRESENT" => WindowsPath::Present,
        _ => WindowsPath::Denied,
    })
}

fn run_windows_script(script: &str, dir: &Path, write: Option<&str>) -> Result<String, String> {
    let file = std::env::temp_dir().join(format!("repols-path-{}.ps1", std::process::id()));
    fs::write(&file, script).map_err(|error| error.to_string())?;
    let mut command = Command::new("powershell");
    command
        .args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-File"])
        .arg(&file)
        .env("REPOLS_INSTALL_DIR", dir)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if let Some(write) = write {
        command.env("REPOLS_PATH_WRITE", write);
    }
    let output = command.output();
    let _ = fs::remove_file(&file);
    let output = output.map_err(|error| error.to_string())?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).into_owned());
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// Baixa o template padrão quando `repols template` não acha a pasta.
/// `false` quando avisou e o comando deve parar.
pub fn prepare_template() -> Result<bool, String> {
    let config = Config::load()?;
    if template::locate(&config).is_some() || config.template.is_some() {
        return Ok(true);
    }
    let home = template::home(&config);
    match template::download_into(&home) {
        Download::Present => Ok(true),
        Download::Cloned => {
            let path = home.display().to_string();
            println!("{}", text::template_downloaded(&path));
            if config.template.is_none() {
                let mut next = config;
                next.set_template(&home);
                let _ = next.save();
            }
            Ok(true)
        }
        Download::NoGit => {
            println!("{}", text::no_git_templates());
            println!("{}", text::template_try_later());
            Ok(false)
        }
        Download::Failed(error) => {
            println!("{}", text::template_download_failed(&error));
            println!("{}", text::template_try_later());
            Ok(false)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn forbidden_folder_matches_download_and_document_in_any_case() {
        assert!(forbidden_folder(Path::new(r"C:\Users\ana\Downloads")));
        assert!(forbidden_folder(Path::new(r"C:\Users\ana\downloads")));
        assert!(forbidden_folder(Path::new("/home/ana/My Documents")));
        assert!(forbidden_folder(Path::new("/tmp/download-old")));
        assert!(forbidden_folder(Path::new("/tmp/DOCUMENT")));
        assert!(!forbidden_folder(Path::new(r"R:\cli")));
        assert!(!forbidden_folder(Path::new("/home/ana/.local/bin")));
    }

    #[test]
    fn previous_platform_config_counts_as_installed() {
        let root = tempfile::tempdir().unwrap();
        let exe_dir = root.path().join("cli");
        fs::create_dir_all(&exe_dir).unwrap();
        let exe = exe_dir.join("repols.exe");
        fs::write(&exe, b"exe").unwrap();
        let platform = root.path().join("platform").join(CONFIG_FILE);
        fs::create_dir_all(platform.parent().unwrap()).unwrap();
        assert!(!already_installed(&exe, &platform));
        fs::write(&platform, b"{}\n").unwrap();
        assert!(already_installed(&exe, &platform));
        fs::write(exe_dir.join(CONFIG_FILE), b"{}\n").unwrap();
        assert!(already_installed(&exe, &platform));
    }

    #[test]
    fn other_path_installs_together() {
        let dest = dest_for_other(r"R:\cli").unwrap();
        assert_eq!(dest.exe_dir, PathBuf::from(r"R:\cli"));
        assert_eq!(dest.config_path, PathBuf::from(r"R:\cli").join(CONFIG_FILE));
        assert_eq!(
            template::beside_config(&dest.config_path),
            PathBuf::from(r"R:\cli").join("template")
        );
        assert!(dest_for_other(r"C:\Users\ana\Downloads").is_err());
    }

    #[test]
    fn user_folder_keeps_the_template_beside_the_config() {
        let windows = PathBuf::from(r"C:\Users\ana\AppData\Roaming\repols\repols.json");
        assert_eq!(
            template::beside_config(&windows),
            PathBuf::from(r"C:\Users\ana\AppData\Roaming\repols\template")
        );
        let linux = PathBuf::from("/home/ana/.config/repols/repols.json");
        assert_eq!(
            template::beside_config(&linux),
            PathBuf::from("/home/ana/.config/repols/template")
        );
    }

    #[test]
    fn install_copies_exe_and_writes_config_beside_it() {
        let root = tempfile::tempdir().unwrap();
        let source = root.path().join("from");
        fs::create_dir_all(&source).unwrap();
        let exe = source.join(if cfg!(windows) { "repols.exe" } else { "repols" });
        fs::write(&exe, b"exe").unwrap();
        let dest_dir = root.path().join("cli");
        let dest = InstallDest {
            exe_dir: dest_dir.clone(),
            config_path: dest_dir.join(CONFIG_FILE),
        };
        let platform = root.path().join("platform").join(CONFIG_FILE);
        install_files(&exe, &dest, &platform).unwrap();
        assert!(dest_dir.join(exe.file_name().unwrap()).is_file());
        assert!(dest.config_path.is_file());
    }

    #[test]
    fn git_question_opens_only_when_git_is_missing_and_the_template_is_absent() {
        assert_eq!(git_ask(true, false, false, true, false), GitAsk::Download);
        assert_eq!(git_ask(false, true, false, true, false), GitAsk::Download);
        assert_eq!(git_ask(false, false, false, true, false), GitAsk::Ask);
        assert_eq!(git_ask(false, false, false, true, true), GitAsk::Install);
        assert_eq!(git_ask(false, false, true, true, false), GitAsk::SkipQuiet);
        assert_eq!(git_ask(false, false, false, false, false), GitAsk::SkipQuiet);
        assert_eq!(git_ask(false, false, true, false, true), GitAsk::Install);
    }

    #[test]
    fn profile_gains_the_directory_once() {
        let first = profile_with_dir("", r"C:\Users\ana\AppData\Roaming\repols").unwrap();
        assert!(first.contains(PROFILE_START));
        assert!(first.contains("export PATH=\"C:\\Users\\ana\\AppData\\Roaming\\repols:$PATH\""));
        assert!(profile_with_dir(&first, r"C:\Users\ana\AppData\Roaming\repols").is_none());
    }
}

/// Copia o executável e grava a config, sem PATH e sem template. Os testes usam isto.
#[cfg(test)]
fn install_files(exe: &Path, dest: &InstallDest, platform: &Path) -> Result<(), String> {
    fs::create_dir_all(&dest.exe_dir).map_err(|error| error.to_string())?;
    if let Some(parent) = dest.config_path.parent() {
        fs::create_dir_all(parent).map_err(|error| error.to_string())?;
    }
    let target = dest.exe_dir.join(exe_name(exe));
    if !same_file(exe, &target) {
        fs::copy(exe, &target).map_err(|error| error.to_string())?;
    }
    if !dest.config_path.is_file() {
        if dest.config_path != platform && platform.is_file() {
            fs::copy(platform, &dest.config_path).map_err(|error| error.to_string())?;
        } else {
            Config::default().save_to(&dest.config_path)?;
        }
    }
    Ok(())
}
