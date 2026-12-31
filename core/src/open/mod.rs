//! Abre um repositório gerenciado num editor ou agente.

use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::config::{plain_path, Config};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tool {
    Cursor,
    Grok,
    Code,
    Codex,
    Claude,
}

impl Tool {
    pub fn parse(name: &str) -> Result<Self, String> {
        match name {
            "cursor" => Ok(Self::Cursor),
            "grok" => Ok(Self::Grok),
            "code" => Ok(Self::Code),
            "codex" => Ok(Self::Codex),
            "claude" => Ok(Self::Claude),
            other => Err(crate::text::unknown_opener(other)),
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Cursor => "cursor",
            Self::Grok => "grok",
            Self::Code => "code",
            Self::Codex => "codex",
            Self::Claude => "claude",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Launch {
    pub program: String,
    pub args: Vec<String>,
    pub dir: PathBuf,
    pub admin: bool,
}

pub fn launch_for(tool: Tool, repo: &Path) -> Launch {
    launch_with(tool, repo, tool.name().to_string(), false)
}

pub fn launch_for_admin(tool: Tool, repo: &Path, admin: bool) -> Launch {
    launch_with(tool, repo, tool.name().to_string(), admin)
}

fn launch_with(tool: Tool, repo: &Path, program: String, admin: bool) -> Launch {
    let dir = plain_path(repo.to_path_buf());
    let text = dir.display().to_string();
    let args = match tool {
        Tool::Cursor | Tool::Code => vec![text],
        Tool::Grok => vec!["--cwd".to_string(), text],
        Tool::Codex => vec!["-C".to_string(), text],
        Tool::Claude => Vec::new(),
    };
    Launch { program, args, dir, admin }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    Saved { name: String },
    SavedPath { name: String, exe: PathBuf },
    Launch(Launch),
}

pub fn prepare(
    default: Option<&str>,
    exe: Option<&str>,
    admin: bool,
    args: &[String],
    config_path: &Path,
) -> Result<Outcome, String> {
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    prepare_at(default, exe, admin, args, config_path, &cwd)
}

fn prepare_at(
    default: Option<&str>,
    exe: Option<&str>,
    admin: bool,
    args: &[String],
    config_path: &Path,
    cwd: &Path,
) -> Result<Outcome, String> {
    if default.is_some() && exe.is_some() {
        return Err(crate::text::use_default_or_path().to_string());
    }
    if let Some(name) = default {
        if !args.is_empty() {
            return Err(crate::text::default_does_not_open().to_string());
        }
        let mut config = Config::load_from(config_path)?;
        let stored = match Tool::parse(name) {
            Ok(tool) => tool.name().to_string(),
            Err(_) if config.opener_paths.contains_key(name) => name.to_string(),
            Err(error) => return Err(error),
        };
        config.opener = Some(stored.clone());
        config.save_to(config_path)?;
        return Ok(Outcome::Saved { name: stored });
    }
    if let Some(exe) = exe {
        let name = match args {
            [name] => name.as_str(),
            _ => return Err(crate::text::open_usage_path().to_string()),
        };
        let stored = Tool::parse(name).map(|tool| tool.name().to_string()).unwrap_or_else(|_| name.to_string());
        let file = Path::new(exe);
        if !file.is_file() {
            return Err(crate::text::not_a_file(&file.display().to_string()));
        }
        let file = plain_path(file.canonicalize().unwrap_or_else(|_| file.to_path_buf()));
        let mut config = Config::load_from(config_path)?;
        config.opener_paths.insert(stored.clone(), file.clone());
        config.save_to(config_path)?;
        return Ok(Outcome::SavedPath { name: stored, exe: file });
    }
    let config = Config::load_from(config_path)?;
    let folder_repo = crate::view::repo_from_folder(cwd, &config.repos);
    let (chosen, target) = match args {
        [] => {
            let Some(repo) = folder_repo.as_ref() else {
                return Err(crate::text::missing_repo_usage().to_string());
            };
            (None, repo.display().to_string())
        }
        [target] => {
            if folder_repo.is_some() && (Tool::parse(target).is_ok() || config.opener_paths.contains_key(target)) {
                (Some(target.as_str()), folder_repo.as_ref().unwrap().display().to_string())
            } else {
                (None, target.clone())
            }
        }
        [name, target] => (Some(name.as_str()), target.clone()),
        _ => return Err(crate::text::open_usage().to_string()),
    };
    let name = match chosen {
        Some(name) => name.to_string(),
        None => config.opener.clone().ok_or_else(|| crate::text::no_default_opener().to_string())?,
    };
    let repo = crate::view::resolve_in(&target, &config.repos, cwd)?;
    if !repo.is_dir() {
        return Err(crate::text::not_a_folder(&plain_path(repo).display().to_string()));
    }
    if let Ok(tool) = Tool::parse(&name) {
        let program = match config.opener_paths.get(tool.name()) {
            Some(path) if path.is_file() => path.display().to_string(),
            Some(path) => return Err(crate::text::not_a_file(&path.display().to_string())),
            None => tool.name().to_string(),
        };
        return Ok(Outcome::Launch(launch_with(tool, &repo, program, admin)));
    }
    let Some(path) = config.opener_paths.get(&name) else {
        return Err(crate::text::unknown_opener(&name));
    };
    if !path.is_file() {
        return Err(crate::text::not_a_file(&path.display().to_string()));
    }
    Ok(Outcome::Launch(launch_folder(path, &repo, admin)))
}

/// Editor registrado pelo usuário. A pasta vai como único argumento, como no `cursor`.
fn launch_folder(program: &Path, repo: &Path, admin: bool) -> Launch {
    let dir = plain_path(repo.to_path_buf());
    let text = dir.display().to_string();
    Launch {
        program: program.display().to_string(),
        args: vec![text],
        dir,
        admin,
    }
}

pub fn execute(launch: &Launch) -> Result<(), String> {
    let mut command = if launch.admin {
        if cfg!(windows) {
            let mut ps = Command::new("powershell");
            let target_str = format!(
                "$p = '{}'; $target = (Get-Command $p -ErrorAction SilentlyContinue).Source; if (-not $target) {{ $target = $p }}; ",
                launch.program.replace('\'', "''")
            );
            let dir_arg = launch.dir.display().to_string().replace('\'', "''");
            let args_part = if launch.args.is_empty() {
                format!("@('{}')", dir_arg)
            } else {
                let joined = launch
                    .args
                    .iter()
                    .map(|a| format!("'{}'", a.replace('\'', "''")))
                    .collect::<Vec<_>>()
                    .join(", ");
                format!("@({})", joined)
            };
            let script = format!(
                "{}if ($target -like '*.cmd' -or $target -like '*.bat') {{ Start-Process cmd.exe -ArgumentList (@('/c', \"`\"$target`\"\") + {}) -WorkingDirectory '{}' -Verb RunAs -WindowStyle Hidden }} else {{ Start-Process -FilePath $target -ArgumentList {} -WorkingDirectory '{}' -Verb RunAs }}",
                target_str, args_part, dir_arg, args_part, dir_arg
            );
            ps.args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-Command", &script]);
            ps
        } else {
            let mut sudo = Command::new("sudo");
            sudo.arg(&launch.program).args(&launch.args).current_dir(&launch.dir);
            sudo
        }
    } else {
        let mut command = Command::new(&launch.program);
        command.args(&launch.args).current_dir(&launch.dir);
        command
    };
    match command.status() {
        Ok(status) if status.success() => Ok(()),
        Ok(status) => {
            let code = status
                .code()
                .map(|n| n.to_string())
                .unwrap_or_else(|| crate::text::no_status().to_string());
            Err(crate::text::exited_with(&launch.program, &code))
        }
        Err(error) if error.kind() == ErrorKind::NotFound => {
            Err(crate::text::program_not_found(&launch.program))
        }
        Err(error) => Err(crate::text::could_not_start(&launch.program, &error.to_string())),
    }
}

pub fn run(default: Option<&str>, exe: Option<&str>, admin: bool, args: &[String], config_path: &Path) -> Result<(), String> {
    match prepare(default, exe, admin, args, config_path)? {
        Outcome::Saved { name } => {
            crate::render::begin_body();
            println!("{}", crate::text::default_opener_is(&name));
            Ok(())
        }
        Outcome::SavedPath { name, exe } => {
            crate::render::begin_body();
            println!("{}", crate::text::opener_path_is(&name, &exe.display().to_string()));
            Ok(())
        }
        Outcome::Launch(launch) => {
            crate::render::begin_body();
            println!("{}", crate::text::opening_with(&launch.dir.display().to_string(), &launch.program));
            execute(&launch)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn repo_config(opener: Option<&str>) -> (tempfile::TempDir, PathBuf, PathBuf) {
        let dir = tempfile::tempdir().unwrap();
        let repo = dir.path().join("mayte");
        fs::create_dir(&repo).unwrap();
        let config_path = dir.path().join("repols.json");
        let mut config = Config::default();
        config.add(repo.clone());
        config.opener = opener.map(str::to_string);
        config.save_to(&config_path).unwrap();
        (dir, repo, config_path)
    }

    #[test]
    fn unknown_opener_lists_the_five_names() {
        let error = Tool::parse("vscode").unwrap_err();
        assert_eq!(error, crate::text::unknown_opener("vscode"));
    }

    #[test]
    fn each_tool_gets_the_argument_that_selects_the_folder() {
        let repo = Path::new(r"D:\proj\mayte");
        let cursor = launch_for(Tool::Cursor, repo);
        assert_eq!(cursor.program, "cursor");
        assert_eq!(cursor.args, vec![r"D:\proj\mayte".to_string()]);
        assert_eq!(launch_for(Tool::Code, repo).program, "code");
        assert_eq!(launch_for(Tool::Grok, repo).args, vec!["--cwd".to_string(), r"D:\proj\mayte".into()]);
        assert_eq!(launch_for(Tool::Codex, repo).args, vec!["-C".to_string(), r"D:\proj\mayte".into()]);
        let claude = launch_for(Tool::Claude, repo);
        assert!(claude.args.is_empty());
        assert_eq!(claude.dir, PathBuf::from(r"D:\proj\mayte"));
    }

    #[test]
    fn default_saves_the_opener_and_keeps_the_repos() {
        let (_dir, repo, config_path) = repo_config(None);
        let outcome = prepare(Some("cursor"), None, false, &[], &config_path).unwrap();
        assert_eq!(outcome, Outcome::Saved { name: "cursor".to_string() });
        let loaded = Config::load_from(&config_path).unwrap();
        assert_eq!(loaded.opener.as_deref(), Some("cursor"));
        assert_eq!(loaded.repos, vec![repo]);
    }

    #[test]
    fn default_with_a_repository_does_not_save() {
        let (_dir, _repo, config_path) = repo_config(None);
        let error = prepare(Some("cursor"), None, false, &["mayte".into()], &config_path).unwrap_err();
        assert_eq!(error, "--default saves the opener and does not open a repository.");
        assert!(Config::load_from(&config_path).unwrap().opener.is_none());
    }

    #[test]
    fn one_argument_uses_the_saved_opener() {
        let (_dir, repo, config_path) = repo_config(Some("cursor"));
        let outcome = prepare(None, None, false, &["mayte".into()], &config_path).unwrap();
        let Outcome::Launch(launch) = outcome else {
            panic!("launch esperado");
        };
        assert_eq!(launch.program, "cursor");
        assert_eq!(launch.args, vec![plain_path(repo).display().to_string()]);
        assert!(!launch.admin);
        assert_eq!(Config::load_from(&config_path).unwrap().opener.as_deref(), Some("cursor"));
    }

    #[test]
    fn open_with_admin_sets_admin_flag() {
        let (_dir, repo, config_path) = repo_config(Some("cursor"));
        let outcome = prepare(None, None, true, &["mayte".into()], &config_path).unwrap();
        let Outcome::Launch(launch) = outcome else {
            panic!("launch esperado");
        };
        assert_eq!(launch.program, "cursor");
        assert_eq!(launch.args, vec![plain_path(repo).display().to_string()]);
        assert!(launch.admin);
    }

    #[test]
    fn an_explicit_tool_does_not_replace_the_saved_one() {
        let (_dir, _repo, config_path) = repo_config(Some("cursor"));
        let outcome = prepare(None, None, false, &["code".into(), "mayte".into()], &config_path).unwrap();
        let Outcome::Launch(launch) = outcome else {
            panic!("launch esperado");
        };
        assert_eq!(launch.program, "code");
        assert!(!launch.admin);
        assert_eq!(Config::load_from(&config_path).unwrap().opener.as_deref(), Some("cursor"));
    }

    #[test]
    fn a_single_tool_name_is_the_repository() {
        let dir = tempfile::tempdir().unwrap();
        let repo = dir.path().join("code");
        fs::create_dir(&repo).unwrap();
        let config_path = dir.path().join("repols.json");
        let mut config = Config::default();
        config.add(repo);
        config.opener = Some("cursor".into());
        config.save_to(&config_path).unwrap();
        let outcome = prepare(None, None, false, &["code".into()], &config_path).unwrap();
        let Outcome::Launch(launch) = outcome else {
            panic!("launch esperado");
        };
        assert_eq!(launch.program, "cursor");
    }

    #[test]
    fn no_default_tells_how_to_set_one() {
        let (_dir, _repo, config_path) = repo_config(None);
        let error = prepare(None, None, false, &["mayte".into()], &config_path).unwrap_err();
        assert_eq!(error, crate::text::no_default_opener());
    }

    #[test]
    fn omitted_repo_and_tool_use_the_current_folder() {
        let (dir, repo, config_path) = repo_config(Some("cursor"));
        let nested = repo.join("docs");
        fs::create_dir(&nested).unwrap();
        let omitted = prepare_at(None, None, false, &[], &config_path, &nested).unwrap();
        let Outcome::Launch(launch) = omitted else {
            panic!("launch esperado");
        };
        assert_eq!(launch.program, "cursor");
        assert_eq!(launch.args, vec![plain_path(repo.clone()).display().to_string()]);
        let tool = prepare_at(None, None, false, &["code".into()], &config_path, &repo).unwrap();
        let Outcome::Launch(launch) = tool else {
            panic!("launch esperado");
        };
        assert_eq!(launch.program, "code");
        let dotted = prepare_at(None, None, false, &[".".into()], &config_path, &nested).unwrap();
        let Outcome::Launch(launch) = dotted else {
            panic!("launch esperado");
        };
        assert_eq!(launch.args, vec![plain_path(repo).display().to_string()]);
        let outside = prepare_at(None, None, false, &[], &config_path, dir.path()).unwrap_err();
        assert_eq!(outside, crate::text::missing_repo_usage());
        let other = dir.path().join("other");
        fs::create_dir(&other).unwrap();
        let mut config = Config::load_from(&config_path).unwrap();
        config.add(other.clone());
        config.save_to(&config_path).unwrap();
        let explicit = prepare_at(None, None, false, &["other".into()], &config_path, &nested).unwrap();
        let Outcome::Launch(launch) = explicit else {
            panic!("launch esperado");
        };
        assert_eq!(launch.args, vec![plain_path(other).display().to_string()]);
    }

    #[test]
    fn a_missing_folder_is_not_opened() {
        let dir = tempfile::tempdir().unwrap();
        let config_path = dir.path().join("repols.json");
        let mut config = Config::default();
        config.add(dir.path().join("gone"));
        config.opener = Some("cursor".into());
        config.save_to(&config_path).unwrap();
        let error = prepare(None, None, false, &["gone".into()], &config_path).unwrap_err();
        assert!(error.contains("is not a folder"));
    }

    #[test]
    fn a_missing_program_names_itself() {
        let launch = Launch {
            program: "repols-opener-missing".to_string(),
            args: Vec::new(),
            dir: std::env::temp_dir(),
            admin: false,
        };
        let error = execute(&launch).unwrap_err();
        assert_eq!(error, "repols-opener-missing was not found.");
    }

    #[test]
    fn the_cursor_command_exits_when_it_is_installed() {
        let probe = Command::new("cursor").arg("--version").output();
        if probe.is_err() {
            return;
        }
        let launch = Launch {
            program: "cursor".to_string(),
            args: vec!["--version".to_string()],
            dir: std::env::temp_dir(),
            admin: false,
        };
        execute(&launch).unwrap();
    }

    #[test]
    fn path_saves_the_executable_for_that_tool() {
        let (dir, repo, config_path) = repo_config(Some("code"));
        let exe = dir.path().join("cursor.cmd");
        fs::write(&exe, "@echo off\r\n").unwrap();
        let outcome = prepare(None, Some(exe.to_str().unwrap()), false, &["cursor".into()], &config_path).unwrap();
        let Outcome::SavedPath { name, exe: saved } = outcome else {
            panic!("caminho esperado");
        };
        assert_eq!(name, "cursor");
        assert_eq!(saved, plain_path(exe.canonicalize().unwrap()));
        let loaded = Config::load_from(&config_path).unwrap();
        assert_eq!(loaded.opener.as_deref(), Some("code"));
        assert_eq!(loaded.repos, vec![repo]);
        let opened = prepare(None, None, false, &["cursor".into(), "mayte".into()], &config_path).unwrap();
        let Outcome::Launch(launch) = opened else {
            panic!("launch esperado");
        };
        assert_eq!(launch.program, saved.display().to_string());
    }

    #[test]
    fn path_rejects_a_missing_file_and_a_repository() {
        let (_dir, _repo, config_path) = repo_config(None);
        let missing = prepare(None, Some(r"D:\no\such\cursor.cmd"), false, &["cursor".into()], &config_path).unwrap_err();
        assert!(missing.contains("is not a file"));
        assert!(Config::load_from(&config_path).unwrap().opener_paths.is_empty());
        let both = prepare(None, Some(r"D:\no\such\cursor.cmd"), false, &["cursor".into(), "mayte".into()], &config_path).unwrap_err();
        assert_eq!(both, "Use: repols open <tool> --path <path>");
        let flags = prepare(Some("cursor"), Some(r"D:\cursor.cmd"), false, &[], &config_path).unwrap_err();
        assert_eq!(flags, "Use --default or --path, not both.");
    }

    #[test]
    fn a_new_name_with_a_path_opens_the_folder() {
        let (dir, repo, config_path) = repo_config(Some("cursor"));
        let exe = dir.path().join("atom.exe");
        fs::write(&exe, "").unwrap();
        let saved = prepare(None, Some(exe.to_str().unwrap()), false, &["atom".into()], &config_path).unwrap();
        let Outcome::SavedPath { name, .. } = saved else {
            panic!("caminho esperado");
        };
        assert_eq!(name, "atom");
        assert_eq!(Config::load_from(&config_path).unwrap().opener.as_deref(), Some("cursor"));
        let missing = prepare(None, None, false, &["idea".into(), "mayte".into()], &config_path).unwrap_err();
        assert_eq!(missing, crate::text::unknown_opener("idea"));
        let opened = prepare(None, None, false, &["atom".into(), "mayte".into()], &config_path).unwrap();
        let Outcome::Launch(launch) = opened else {
            panic!("launch esperado");
        };
        assert_eq!(launch.program, plain_path(exe.canonicalize().unwrap()).display().to_string());
        assert_eq!(launch.args, vec![plain_path(repo).display().to_string()]);
        let standard = prepare(Some("atom"), None, false, &[], &config_path).unwrap();
        assert_eq!(standard, Outcome::Saved { name: "atom".to_string() });
    }
}
