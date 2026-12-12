//! `init`: cria o `.managed-repo`, acrescenta a regra e registra o caminho.

use std::path::{Path, PathBuf};

use crate::compat;
use crate::config::Config;
use crate::domain::CLI_VERSION;
use crate::managed::ManagedFile;

pub fn init_with(path: &Path, config_path: &Path) -> Result<PathBuf, String> {
    if !path.is_dir() {
        return Err(format!("não é uma pasta: {}", path.display()));
    }
    let path = path.canonicalize().map_err(|e| format!("caminho: {e}"))?;
    let marker = path.join(".managed-repo");
    if !marker.exists() {
        ManagedFile::create(&marker, CLI_VERSION)?;
    }
    compat::apply(&path)?;
    let mut config = Config::load_from(config_path)?;
    config.add(path.clone());
    config.save_to(config_path)?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn init_is_idempotent_and_keeps_existing_rules() {
        let dir = tempfile::tempdir().unwrap();
        let repo = dir.path().join("repo");
        fs::create_dir_all(repo.join(".cursor/rules")).unwrap();
        fs::write(repo.join("AGENTS.md"), "regra antiga\n").unwrap();
        fs::write(repo.join(".cursor/rules/existente.mdc"), "nao mexer\n").unwrap();
        let config = dir.path().join("repols.json");

        let first = init_with(&repo, &config).unwrap();
        let second = init_with(&repo, &config).unwrap();
        assert_eq!(first, second);

        let agents = fs::read_to_string(repo.join("AGENTS.md")).unwrap();
        assert!(agents.starts_with("regra antiga\n"));
        assert_eq!(agents.matches(".managed-repo").count(), 1);
        assert_eq!(
            fs::read_to_string(repo.join(".cursor/rules/existente.mdc")).unwrap(),
            "nao mexer\n"
        );
        assert!(repo.join(".cursor/rules/repols.mdc").is_file());

        let managed = ManagedFile::read(&repo.join(".managed-repo")).unwrap();
        assert_eq!(managed.version, CLI_VERSION);
        assert!(managed.data.own_updated_at().is_none());

        let loaded = Config::load_from(&config).unwrap();
        assert_eq!(loaded.repos, vec![first]);
    }

    #[test]
    fn init_creates_agents_when_the_repo_has_none() {
        let dir = tempfile::tempdir().unwrap();
        let repo = dir.path().join("vazio");
        fs::create_dir(&repo).unwrap();
        let config = dir.path().join("repols.json");
        init_with(&repo, &config).unwrap();
        let agents = fs::read_to_string(repo.join("AGENTS.md")).unwrap();
        assert!(agents.contains(".managed-repo"));
        assert!(repo.join(".managed-repo").is_file());
    }
}
