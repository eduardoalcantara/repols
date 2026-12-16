//! Abre a pasta de um repositório numa janela nova do Explorer.

use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::config::{plain_path, Config};

pub fn prepare(target: &str, config_path: &Path) -> Result<PathBuf, String> {
    let config = Config::load_from(config_path)?;
    let repo = crate::view::resolve(target, &config.repos)?;
    if !repo.is_dir() {
        return Err(crate::text::not_a_folder(&plain_path(repo).display().to_string()));
    }
    Ok(plain_path(repo))
}

/// `/n` pede uma janela nova. O Explorer devolve o prompt assim que a janela abre.
pub fn explorer_args(path: &Path) -> Vec<String> {
    vec!["/n".to_string(), path.display().to_string()]
}

pub fn run(target: &str, config_path: &Path) -> Result<(), String> {
    let path = prepare(target, config_path)?;
    println!("{}", crate::text::opening_explorer(&path.display().to_string()));
    open_explorer(&path)
}

fn open_explorer(path: &Path) -> Result<(), String> {
    #[cfg(windows)]
    {
        let args = explorer_args(path);
        match Command::new("explorer.exe").args(&args).spawn() {
            Ok(_) => Ok(()),
            Err(error) if error.kind() == ErrorKind::NotFound => Err(crate::text::program_not_found("explorer.exe")),
            Err(error) => Err(crate::text::could_not_start("explorer.exe", &error.to_string())),
        }
    }
    #[cfg(not(windows))]
    {
        let _ = path;
        Err(crate::text::browse_windows_only().to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn browse_resolves_the_folder() {
        let dir = tempfile::tempdir().unwrap();
        let repo = dir.path().join("mayte");
        fs::create_dir(&repo).unwrap();
        let config_path = dir.path().join("repols.json");
        let mut config = Config::load_from(&config_path).unwrap();
        config.repos.push(repo.clone());
        config.save_to(&config_path).unwrap();
        let opened = prepare("mayte", &config_path).unwrap();
        assert_eq!(opened, plain_path(repo.clone()));
        assert_eq!(explorer_args(&repo), vec!["/n".to_string(), plain_path(repo).display().to_string()]);
    }

    #[test]
    fn a_missing_folder_is_not_opened() {
        let dir = tempfile::tempdir().unwrap();
        let repo = dir.path().join("gone");
        let config_path = dir.path().join("repols.json");
        let mut config = Config::load_from(&config_path).unwrap();
        config.repos.push(repo.clone());
        config.save_to(&config_path).unwrap();
        let error = prepare("gone", &config_path).unwrap_err();
        assert_eq!(error, crate::text::not_a_folder(&plain_path(repo).display().to_string()));
    }
}
