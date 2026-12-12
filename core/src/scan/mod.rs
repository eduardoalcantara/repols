//! Procura repositórios git e separa quem já tem `.managed-repo`.

use std::fs;
use std::path::{Path, PathBuf};

use crate::config::Config;
use crate::init;

const SKIP: &[&str] = &[".git", "node_modules", "target"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Discovery {
    pub managed: Vec<PathBuf>,
    pub outsiders: Vec<PathBuf>,
}

impl Default for Discovery {
    fn default() -> Self {
        Self { managed: Vec::new(), outsiders: Vec::new() }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Choice {
    Stop,
    InitAll,
    Pick(Vec<usize>),
}

pub fn discover(root: &Path) -> Result<Discovery, String> {
    if !root.exists() {
        return Err(format!("pasta não encontrada: {}", root.display()));
    }
    let mut found = Discovery::default();
    visit(root, &mut found, true);
    found.managed.sort();
    found.outsiders.sort();
    Ok(found)
}

pub fn discover_all_drives() -> Discovery {
    let mut found = Discovery::default();
    for drive in drives() {
        visit(&drive, &mut found, true);
    }
    found.managed.sort();
    found.outsiders.sort();
    found
}

/// `--quiet` sem `--force` termina. Os dois juntos inicializam todos os de fora.
pub fn resolve_choice(quiet: bool, force: bool) -> Option<Choice> {
    if quiet && force {
        Some(Choice::InitAll)
    } else if quiet {
        Some(Choice::Stop)
    } else {
        None
    }
}

pub fn parse_menu(answer: &str) -> Option<Menu> {
    match answer.trim() {
        "" | "0" => Some(Menu::Stop),
        "1" => Some(Menu::InitAll),
        "2" => Some(Menu::Pick),
        _ => None,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Menu {
    Stop,
    InitAll,
    Pick,
}

pub fn parse_picks(answer: &str, len: usize) -> Result<Vec<usize>, String> {
    let answer = answer.trim();
    if answer.is_empty() {
        return Ok(Vec::new());
    }
    let mut picks = Vec::new();
    for token in answer.split_whitespace() {
        let number: usize = token.parse().map_err(|_| format!("número inválido: {token}"))?;
        if number == 0 || number > len {
            return Err(format!("número fora da lista: {number}"));
        }
        let index = number - 1;
        if !picks.contains(&index) {
            picks.push(index);
        }
    }
    Ok(picks)
}

pub fn execute(found: &Discovery, choice: Choice, config_path: &Path) -> Result<(), String> {
    let mut config = Config::load_from(config_path)?;
    for path in &found.managed {
        config.add(path.clone());
    }
    config.save_to(config_path)?;
    let targets: Vec<&Path> = match &choice {
        Choice::Stop => Vec::new(),
        Choice::InitAll => found.outsiders.iter().map(PathBuf::as_path).collect(),
        Choice::Pick(indexes) => indexes.iter().map(|index| found.outsiders[*index].as_path()).collect(),
    };
    for path in targets {
        init::init_with(path, config_path)?;
    }
    Ok(())
}

fn visit(dir: &Path, found: &mut Discovery, is_root: bool) {
    if !is_root {
        if let Some(name) = dir.file_name().and_then(|name| name.to_str()) {
            if SKIP.contains(&name) {
                return;
            }
        }
    }
    if dir.join(".git").exists() {
        let path = dir.canonicalize().unwrap_or_else(|_| dir.to_path_buf());
        if dir.join(".managed-repo").is_file() {
            found.managed.push(path);
        } else {
            found.outsiders.push(path);
        }
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        if kind.is_symlink() || !kind.is_dir() {
            continue;
        }
        visit(&path, found, false);
    }
}

fn drives() -> Vec<PathBuf> {
    #[cfg(windows)]
    {
        (b'A'..=b'Z')
            .filter_map(|letter| {
                let path = PathBuf::from(format!("{}:\\", letter as char));
                path.exists().then_some(path)
            })
            .collect()
    }
    #[cfg(not(windows))]
    {
        vec![PathBuf::from("/")]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::managed::ManagedFile;
    use std::fs;

    fn git_dir(path: &Path) {
        fs::create_dir_all(path.join(".git")).unwrap();
    }

    #[test]
    fn separates_managed_from_outsiders_and_skips_heavy_dirs() {
        let dir = tempfile::tempdir().unwrap();
        let managed = dir.path().join("managed");
        let outside = dir.path().join("outside");
        let nested = outside.join("nested");
        let hidden = dir.path().join("node_modules/pkg");
        let built = dir.path().join("target/pkg");
        git_dir(&managed);
        git_dir(&outside);
        git_dir(&nested);
        git_dir(&hidden);
        git_dir(&built);
        ManagedFile::create(&managed.join(".managed-repo"), "0.1.0").unwrap();

        let found = discover(dir.path()).unwrap();
        assert_eq!(found.managed.len(), 1);
        assert!(found.managed[0].ends_with("managed"));
        assert_eq!(found.outsiders.len(), 2);
        assert!(found.outsiders.iter().all(|path| !path.components().any(|c| c.as_os_str() == "node_modules" || c.as_os_str() == "target")));
    }

    #[test]
    fn quiet_stops_and_force_inits_all() {
        assert_eq!(resolve_choice(true, false), Some(Choice::Stop));
        assert_eq!(resolve_choice(true, true), Some(Choice::InitAll));
        assert_eq!(resolve_choice(false, false), None);
        assert_eq!(parse_menu(""), Some(Menu::Stop));
        assert_eq!(parse_menu("1"), Some(Menu::InitAll));
        assert!(matches!(parse_menu("2"), Some(Menu::Pick)));
        assert_eq!(parse_picks("2 2 1", 3).unwrap(), vec![1, 0]);
        assert!(parse_picks("4", 2).is_err());
    }

    #[test]
    fn stop_absorbs_managed_and_pick_inits_only_the_choice() {
        let dir = tempfile::tempdir().unwrap();
        let managed = dir.path().join("managed");
        let one = dir.path().join("one");
        let two = dir.path().join("two");
        git_dir(&managed);
        git_dir(&one);
        git_dir(&two);
        ManagedFile::create(&managed.join(".managed-repo"), "0.1.0").unwrap();
        let found = discover(dir.path()).unwrap();
        let config = dir.path().join("repols.json");

        execute(&found, Choice::Stop, &config).unwrap();
        let loaded = Config::load_from(&config).unwrap();
        assert_eq!(loaded.repos.len(), 1);
        assert!(!one.join(".managed-repo").exists());

        let index = found.outsiders.iter().position(|path| path.ends_with("two")).unwrap();
        execute(&found, Choice::Pick(vec![index]), &config).unwrap();
        assert!(two.join(".managed-repo").is_file());
        assert!(!one.join(".managed-repo").exists());
        assert_eq!(Config::load_from(&config).unwrap().repos.len(), 2);

        execute(&found, Choice::InitAll, &config).unwrap();
        assert!(one.join(".managed-repo").is_file());
        assert_eq!(Config::load_from(&config).unwrap().repos.len(), 3);
    }
}
