//! Abre um repositório gerenciado num editor ou agente.

use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::config::{plain_path, Config};

const NAMES: &str = "cursor, grok, code, codex or claude";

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
            other => Err(format!("Unknown opener '{other}'. Use {NAMES}.")),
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
}

pub fn launch_for(tool: Tool, repo: &Path) -> Launch {
    launch_with(tool, repo, tool.name().to_string())
}

fn launch_with(tool: Tool, repo: &Path, program: String) -> Launch {
    let dir = plain_path(repo.to_path_buf());
    let text = dir.display().to_string();
    let args = match tool {
        Tool::Cursor | Tool::Code => vec![text],
        Tool::Grok => vec!["--cwd".to_string(), text],
        Tool::Codex => vec!["-C".to_string(), text],
        Tool::Claude => Vec::new(),
    };
    Launch { program, args, dir }
}

#[derive(Debug, PartialEq, Eq)]
pub enum Outcome {
    Saved { tool: Tool },
    SavedPath { tool: Tool, exe: PathBuf },
    Launch(Launch),
}

pub fn prepare(
    default: Option<&str>,
    exe: Option<&str>,
    args: &[String],
    config_path: &Path,
) -> Result<Outcome, String> {
    if default.is_some() && exe.is_some() {
        return Err("Use --default or --path, not both.".to_string());
    }
    if let Some(name) = default {
        if !args.is_empty() {
            return Err("--default saves the opener and does not open a repository.".to_string());
        }
        let tool = Tool::parse(name)?;
        let mut config = Config::load_from(config_path)?;
        config.opener = Some(tool.name().to_string());
        config.save_to(config_path)?;
        return Ok(Outcome::Saved { tool });
    }
    if let Some(exe) = exe {
        let name = match args {
            [name] => name.as_str(),
            _ => return Err("Use: repols open <tool> --path <path>".to_string()),
        };
        let tool = Tool::parse(name)?;
        let file = Path::new(exe);
        if !file.is_file() {
            return Err(format!("{} is not a file.", file.display()));
        }
        let file = plain_path(file.canonicalize().unwrap_or_else(|_| file.to_path_buf()));
        let mut config = Config::load_from(config_path)?;
        config.opener_paths.insert(tool.name().to_string(), file.clone());
        config.save_to(config_path)?;
        return Ok(Outcome::SavedPath { tool, exe: file });
    }
    let (chosen, target) = match args {
        [] => return Err("Missing repository. Use: repols open <repo>".to_string()),
        [target] => (None, target.as_str()),
        [name, target] => (Some(Tool::parse(name)?), target.as_str()),
        _ => return Err("Use: repols open <repo> or repols open <tool> <repo>".to_string()),
    };
    let config = Config::load_from(config_path)?;
    let tool = match chosen {
        Some(tool) => tool,
        None => {
            let name = config.opener.as_deref().ok_or_else(|| {
                "No default opener. Set one with: repols open --default cursor".to_string()
            })?;
            Tool::parse(name)?
        }
    };
    let repo = crate::view::resolve(target, &config.repos)?;
    if !repo.is_dir() {
        return Err(format!("{} is not a folder.", plain_path(repo).display()));
    }
    let program = match config.opener_paths.get(tool.name()) {
        Some(path) if path.is_file() => path.display().to_string(),
        Some(path) => return Err(format!("{} is not a file.", path.display())),
        None => tool.name().to_string(),
    };
    Ok(Outcome::Launch(launch_with(tool, &repo, program)))
}

pub fn execute(launch: &Launch) -> Result<(), String> {
    let mut command = Command::new(&launch.program);
    command.args(&launch.args).current_dir(&launch.dir);
    match command.status() {
        Ok(status) if status.success() => Ok(()),
        Ok(status) => {
            let code = status
                .code()
                .map(|n| n.to_string())
                .unwrap_or_else(|| "no status".to_string());
            Err(format!("{} exited with status {code}.", launch.program))
        }
        Err(error) if error.kind() == ErrorKind::NotFound => {
            Err(format!("{} was not found.", launch.program))
        }
        Err(error) => Err(format!("could not start {}: {error}", launch.program)),
    }
}

pub fn run(default: Option<&str>, exe: Option<&str>, args: &[String], config_path: &Path) -> Result<(), String> {
    match prepare(default, exe, args, config_path)? {
        Outcome::Saved { tool } => {
            println!("Default opener is {}.", tool.name());
            Ok(())
        }
        Outcome::SavedPath { tool, exe } => {
            println!("Opener {} is {}.", tool.name(), exe.display());
            Ok(())
        }
        Outcome::Launch(launch) => {
            println!("Opening {} with {}.", launch.dir.display(), launch.program);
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
        assert_eq!(error, format!("Unknown opener 'vscode'. Use {NAMES}."));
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
        let outcome = prepare(Some("cursor"), None, &[], &config_path).unwrap();
        assert_eq!(outcome, Outcome::Saved { tool: Tool::Cursor });
        let loaded = Config::load_from(&config_path).unwrap();
        assert_eq!(loaded.opener.as_deref(), Some("cursor"));
        assert_eq!(loaded.repos, vec![repo]);
    }

    #[test]
    fn default_with_a_repository_does_not_save() {
        let (_dir, _repo, config_path) = repo_config(None);
        let error = prepare(Some("cursor"), None, &["mayte".into()], &config_path).unwrap_err();
        assert_eq!(error, "--default saves the opener and does not open a repository.");
        assert!(Config::load_from(&config_path).unwrap().opener.is_none());
    }

    #[test]
    fn one_argument_uses_the_saved_opener() {
        let (_dir, repo, config_path) = repo_config(Some("cursor"));
        let outcome = prepare(None, None, &["mayte".into()], &config_path).unwrap();
        let Outcome::Launch(launch) = outcome else {
            panic!("launch esperado");
        };
        assert_eq!(launch.program, "cursor");
        assert_eq!(launch.args, vec![plain_path(repo).display().to_string()]);
        assert_eq!(Config::load_from(&config_path).unwrap().opener.as_deref(), Some("cursor"));
    }

    #[test]
    fn an_explicit_tool_does_not_replace_the_saved_one() {
        let (_dir, _repo, config_path) = repo_config(Some("cursor"));
        let outcome = prepare(None, None, &["code".into(), "mayte".into()], &config_path).unwrap();
        let Outcome::Launch(launch) = outcome else {
            panic!("launch esperado");
        };
        assert_eq!(launch.program, "code");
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
        let outcome = prepare(None, None, &["code".into()], &config_path).unwrap();
        let Outcome::Launch(launch) = outcome else {
            panic!("launch esperado");
        };
        assert_eq!(launch.program, "cursor");
    }

    #[test]
    fn no_default_tells_how_to_set_one() {
        let (_dir, _repo, config_path) = repo_config(None);
        let error = prepare(None, None, &["mayte".into()], &config_path).unwrap_err();
        assert_eq!(error, "No default opener. Set one with: repols open --default cursor");
    }

    #[test]
    fn a_missing_folder_is_not_opened() {
        let dir = tempfile::tempdir().unwrap();
        let config_path = dir.path().join("repols.json");
        let mut config = Config::default();
        config.add(dir.path().join("gone"));
        config.opener = Some("cursor".into());
        config.save_to(&config_path).unwrap();
        let error = prepare(None, None, &["gone".into()], &config_path).unwrap_err();
        assert!(error.contains("is not a folder"));
    }

    #[test]
    fn a_missing_program_names_itself() {
        let launch = Launch {
            program: "repols-opener-missing".to_string(),
            args: Vec::new(),
            dir: std::env::temp_dir(),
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
        };
        execute(&launch).unwrap();
    }

    #[test]
    fn path_saves_the_executable_for_that_tool() {
        let (dir, repo, config_path) = repo_config(Some("code"));
        let exe = dir.path().join("cursor.cmd");
        fs::write(&exe, "@echo off\r\n").unwrap();
        let outcome = prepare(None, Some(exe.to_str().unwrap()), &["cursor".into()], &config_path).unwrap();
        let Outcome::SavedPath { tool, exe: saved } = outcome else {
            panic!("caminho esperado");
        };
        assert_eq!(tool, Tool::Cursor);
        assert_eq!(saved, plain_path(exe.canonicalize().unwrap()));
        let loaded = Config::load_from(&config_path).unwrap();
        assert_eq!(loaded.opener.as_deref(), Some("code"));
        assert_eq!(loaded.repos, vec![repo]);
        let opened = prepare(None, None, &["cursor".into(), "mayte".into()], &config_path).unwrap();
        let Outcome::Launch(launch) = opened else {
            panic!("launch esperado");
        };
        assert_eq!(launch.program, saved.display().to_string());
    }

    #[test]
    fn path_rejects_a_missing_file_and_a_repository() {
        let (_dir, _repo, config_path) = repo_config(None);
        let missing = prepare(None, Some(r"D:\no\such\cursor.cmd"), &["cursor".into()], &config_path).unwrap_err();
        assert!(missing.contains("is not a file"));
        assert!(Config::load_from(&config_path).unwrap().opener_paths.is_empty());
        let both = prepare(None, Some(r"D:\no\such\cursor.cmd"), &["cursor".into(), "mayte".into()], &config_path).unwrap_err();
        assert_eq!(both, "Use: repols open <tool> --path <path>");
        let flags = prepare(Some("cursor"), Some(r"D:\cursor.cmd"), &[], &config_path).unwrap_err();
        assert_eq!(flags, "Use --default or --path, not both.");
    }
}
