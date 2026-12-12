//! Configuração do repols: a lista de repositórios gerenciados.

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Config {
    pub repos: Vec<PathBuf>,
}

impl Default for Config {
    fn default() -> Self {
        Self { repos: Vec::new() }
    }
}

impl Config {
    pub fn path() -> PathBuf {
        config_dir().join("repols").join("repols.json")
    }

    pub fn load() -> Result<Self, String> {
        Self::load_from(&Self::path())
    }

    pub fn load_from(path: &Path) -> Result<Self, String> {
        if !path.exists() {
            return Ok(Self::default());
        }
        let text = fs::read_to_string(path).map_err(|e| format!("ler config: {e}"))?;
        serde_json::from_str(&text).map_err(|e| format!("config inválido: {e}"))
    }

    pub fn save(&self) -> Result<(), String> {
        self.save_to(&Self::path())
    }

    pub fn save_to(&self, path: &Path) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| format!("criar pasta do config: {e}"))?;
        }
        let text = serde_json::to_string_pretty(self).map_err(|e| format!("serializar config: {e}"))?;
        fs::write(path, text + "\n").map_err(|e| format!("gravar config: {e}"))
    }

    pub fn contains(&self, path: &Path) -> bool {
        self.repos.iter().any(|repo| repo == path)
    }

    pub fn add(&mut self, path: PathBuf) -> bool {
        if self.contains(&path) {
            return false;
        }
        self.repos.push(path);
        true
    }
}

fn config_dir() -> PathBuf {
    dirs::config_dir().unwrap_or_else(|| PathBuf::from("."))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_empty_and_filled() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("repols.json");
        let loaded = Config::load_from(&path).unwrap();
        assert!(loaded.repos.is_empty());

        let mut config = Config::default();
        assert!(config.add(PathBuf::from("D:/proj/a")));
        assert!(!config.add(PathBuf::from("D:/proj/a")));
        config.add(PathBuf::from("D:/proj/b"));
        config.save_to(&path).unwrap();

        let again = Config::load_from(&path).unwrap();
        assert_eq!(again.repos.len(), 2);
        assert_eq!(again, config);
    }

    #[test]
    fn path_ends_at_repols_json() {
        let path = Config::path();
        assert_eq!(path.file_name().and_then(|n| n.to_str()), Some("repols.json"));
        assert_eq!(
            path.parent().and_then(|p| p.file_name()).and_then(|n| n.to_str()),
            Some("repols")
        );
    }
}
