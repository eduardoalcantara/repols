//! Tira repositórios da lista. A opção da pasta só troca o `.managed-repo`.

use std::fs;
use std::path::{Path, PathBuf};

use crate::config::Config;

pub const LEAVE_RULE: &str = "remove this file from this repo and remove the rules that point to this file, in the main rules file of this repo.";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    ListOnly,
    ListAndFolder,
}

pub fn lines(path: &Path, mode: Mode, error: Option<&str>) -> Vec<String> {
    let text = path.display().to_string();
    if let Some(error) = error {
        return vec![
            format!("{text} could not be removed because:"),
            format!("[{error}]"),
        ];
    }
    let tail = match mode {
        Mode::ListOnly => "was removed from the list.",
        Mode::ListAndFolder => "was removed from the list and the repo folder.",
    };
    vec![format!("{text} {tail}")]
}

pub fn execute<R>(repos: &[PathBuf], picks: &[usize], mode: Mode, config_path: &Path, mut report: R) -> Result<(), String>
where
    R: FnMut(&Path, Option<&str>),
{
    let mut config = Config::load_from(config_path)?;
    for index in picks {
        let path = &repos[*index];
        match apply_one(&mut config, path, mode, config_path) {
            Ok(()) => report(path, None),
            Err(error) => report(path, Some(&error)),
        }
    }
    Ok(())
}

fn apply_one(config: &mut Config, path: &Path, mode: Mode, config_path: &Path) -> Result<(), String> {
    if mode == Mode::ListAndFolder {
        let marker = path.join(".managed-repo");
        if !marker.is_file() {
            return Err(format!("no .managed-repo: {}", marker.display()));
        }
        fs::write(&marker, format!("{LEAVE_RULE}\n")).map_err(|e| format!("write {}: {e}", marker.display()))?;
    }
    if !config.contains(path) {
        return Err("not in the list".to_string());
    }
    let mut next = config.clone();
    next.remove(path);
    next.save_to(config_path)?;
    *config = next;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_name_the_two_successes_and_the_failure() {
        let path = Path::new(r"D:\proj\cast");
        assert_eq!(
            lines(path, Mode::ListOnly, None),
            vec![r"D:\proj\cast was removed from the list."]
        );
        assert_eq!(
            lines(path, Mode::ListAndFolder, None),
            vec![r"D:\proj\cast was removed from the list and the repo folder."]
        );
        assert_eq!(
            lines(path, Mode::ListOnly, Some("not in the list")),
            vec![
                r"D:\proj\cast could not be removed because:".to_string(),
                "[not in the list]".to_string(),
            ]
        );
    }

    #[test]
    fn list_only_drops_the_path_and_keeps_the_file() {
        let dir = tempfile::tempdir().unwrap();
        let repo = dir.path().join("cast");
        fs::create_dir(&repo).unwrap();
        let marker = repo.join(".managed-repo");
        fs::write(&marker, "version = \"0.1.0\"\n").unwrap();
        let config_path = dir.path().join("repols.json");
        let mut config = Config::default();
        config.add(repo.clone());
        config.save_to(&config_path).unwrap();

        let mut seen = Vec::new();
        execute(&[repo.clone()], &[0], Mode::ListOnly, &config_path, |path, error| {
            seen.push((path.to_path_buf(), error.map(str::to_string)));
        })
        .unwrap();

        assert_eq!(seen, vec![(repo, None)]);
        assert!(Config::load_from(&config_path).unwrap().repos.is_empty());
        assert_eq!(fs::read_to_string(marker).unwrap(), "version = \"0.1.0\"\n");
    }

    #[test]
    fn folder_mode_replaces_the_file_and_a_failure_does_not_stop_the_next() {
        let dir = tempfile::tempdir().unwrap();
        let missing = dir.path().join("missing");
        let repo = dir.path().join("guia");
        fs::create_dir(&repo).unwrap();
        let marker = repo.join(".managed-repo");
        fs::write(&marker, "version = \"0.1.0\"\n").unwrap();
        let config_path = dir.path().join("repols.json");
        let mut config = Config::default();
        config.add(missing.clone());
        config.add(repo.clone());
        config.save_to(&config_path).unwrap();

        let mut errors = Vec::new();
        execute(&[missing.clone(), repo.clone()], &[0, 1], Mode::ListAndFolder, &config_path, |_path, error| {
            errors.push(error.map(str::to_string));
        })
        .unwrap();

        assert!(errors[0].as_ref().unwrap().contains("no .managed-repo"));
        assert!(errors[1].is_none());
        assert_eq!(fs::read_to_string(marker).unwrap(), format!("{LEAVE_RULE}\n"));
        let left = Config::load_from(&config_path).unwrap();
        assert_eq!(left.repos, vec![missing]);
    }
}
