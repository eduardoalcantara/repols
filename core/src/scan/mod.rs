//! Procura repositórios git e separa quem já tem `.managed-repo`.

use std::fs;
use std::path::{Path, PathBuf};

use crate::config::Config;
use crate::init;

const SKIP: &[&str] = &[".git", "node_modules", "target"];

pub fn is_ignored_dir(name: &str) -> bool {
    if SKIP.contains(&name) {
        return true;
    }
    let lower = name.to_ascii_lowercase();
    lower == "$recycle.bin"
        || lower == "system volume information"
        || lower == "$winreagent"
        || lower == ".trash"
        || lower == ".trashes"
        || lower.starts_with(".trash-")
}

pub fn is_ignored_path(path: &Path) -> bool {
    for component in path.components() {
        if let Some(name) = component.as_os_str().to_str() {
            if is_ignored_dir(name) {
                return true;
            }
        }
    }
    false
}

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
        return Err(crate::text::folder_not_found(&root.display().to_string()));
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

/// `--quiet` without `--force` stops. Together they manage every outsider.
pub fn resolve_choice(quiet: bool, force: bool) -> Option<Choice> {
    if quiet && force {
        Some(Choice::InitAll)
    } else if quiet {
        Some(Choice::Stop)
    } else {
        None
    }
}

pub fn execute<R>(found: &Discovery, choice: Choice, config_path: &Path, mut report: R) -> Result<(), String>
where
    R: FnMut(&Path, Option<&str>),
{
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
        match init::init_with(path, config_path) {
            Ok(registered) => report(&registered, None),
            Err(error) => report(path, Some(&error)),
        }
    }
    Ok(())
}

fn visit(dir: &Path, found: &mut Discovery, _is_root: bool) {
    if let Some(name) = dir.file_name().and_then(|name| name.to_str()) {
        if is_ignored_dir(name) {
            return;
        }
    }
    if dir.join(".git").exists() {
        let path = crate::config::plain_path(dir.canonicalize().unwrap_or_else(|_| dir.to_path_buf()));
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
    fn skips_recycle_bin_and_system_volume_information() {
        let dir = tempfile::tempdir().unwrap();
        let normal = dir.path().join("normal");
        let recycle = dir.path().join("$RECYCLE.BIN").join("deleted-repo");
        let sys_vol = dir.path().join("System Volume Information").join("repo");
        let trash = dir.path().join(".Trash-1000").join("repo");
        git_dir(&normal);
        git_dir(&recycle);
        git_dir(&sys_vol);
        git_dir(&trash);
        ManagedFile::create(&normal.join(".managed-repo"), "0.1.0").unwrap();
        ManagedFile::create(&recycle.join(".managed-repo"), "0.1.0").unwrap();

        let found = discover(dir.path()).unwrap();
        assert_eq!(found.managed.len(), 1);
        assert!(found.managed[0].ends_with("normal"));
        assert_eq!(found.outsiders.len(), 0);
    }

    #[test]
    fn quiet_stops_and_force_inits_all() {
        assert_eq!(resolve_choice(true, false), Some(Choice::Stop));
        assert_eq!(resolve_choice(true, true), Some(Choice::InitAll));
        assert_eq!(resolve_choice(false, false), None);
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

        execute(&found, Choice::Stop, &config, |_, _| {}).unwrap();
        let loaded = Config::load_from(&config).unwrap();
        assert_eq!(loaded.repos.len(), 1);
        assert!(!one.join(".managed-repo").exists());

        let index = found.outsiders.iter().position(|path| path.ends_with("two")).unwrap();
        execute(&found, Choice::Pick(vec![index]), &config, |_, _| {}).unwrap();
        assert!(two.join(".managed-repo").is_file());
        assert!(!one.join(".managed-repo").exists());
        assert_eq!(Config::load_from(&config).unwrap().repos.len(), 2);

        execute(&found, Choice::InitAll, &config, |_, _| {}).unwrap();
        assert!(one.join(".managed-repo").is_file());
        assert_eq!(Config::load_from(&config).unwrap().repos.len(), 3);
    }

    #[test]
    fn a_failure_is_reported_and_the_next_repo_still_initializes() {
        let dir = tempfile::tempdir().unwrap();
        let good = dir.path().join("good");
        fs::create_dir(&good).unwrap();
        let missing = dir.path().join("missing");
        let found = Discovery {
            managed: Vec::new(),
            outsiders: vec![missing.clone(), good.clone()],
        };
        let config = dir.path().join("repols.json");
        let mut reports = Vec::new();
        execute(&found, Choice::InitAll, &config, |path, error| {
            reports.push((path.to_path_buf(), error.map(str::to_string)));
        })
        .unwrap();
        assert!(reports[0].0.ends_with("missing"));
        assert!(reports[0].1.is_some());
        assert!(reports[1].0.ends_with("good"));
        assert!(reports[1].1.is_none());
        assert!(good.join(".managed-repo").is_file());
    }
}
