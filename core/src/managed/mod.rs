//! Arquivo `.managed-repo`.
//!
//! A criação é [`ManagedFile::create`]. [`ManagedFile::replace_rules`] troca
//! só a seção 1 e a versão. [`ManagedFile::set_updated_at`] preenche
//! `updated_at` quando o campo está vazio e preserva o resto da seção 2.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

/// Texto da seção 1. Único ponto; a atualização de regras reusa este texto.
pub const COMPAT_RULES: &str = "\
Compatibility rules for repols.

- Update this `.managed-repo` file before the commit, so it lands in the same staged commit. Never update it after the commit.
- Each file inside a state folder is a task. The count is recursive: subfolders count.
- The task container is `container` (`specs` or `tasks`). The state folders are `to-do`, `doing` and `done`. An extra folder counts only when `extra` maps it to one of those three states.
- Custom status is a feature. The AI asks the user whether they want a custom status or the defaults. The rules for each custom status live in this repository. When the feature is on, write the short text in `custom_status`.
- Write `stack` in a few words: the languages and frameworks, for example rust+tauri or java21+angular19.
- Write `description` in a few words: what this repository does.
";

/// Seção 2. Campos vazios são informação ausente, não erro.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct ManagedData {
    #[serde(default)]
    pub updated_at: String,
    #[serde(default)]
    pub prompt: String,
    #[serde(default)]
    pub started_at: String,
    #[serde(default)]
    pub finished_at: String,
    #[serde(default)]
    pub duration: String,
    #[serde(default)]
    pub container: String,
    #[serde(default)]
    pub custom_status: String,
    #[serde(default)]
    pub stack: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub extra: BTreeMap<String, String>,
}

impl ManagedData {
    /// Timestamp próprio do repositório. Vazio significa que a spec 04 cai no git.
    pub fn own_updated_at(&self) -> Option<&str> {
        let text = self.updated_at.trim();
        if text.is_empty() { None } else { Some(text) }
    }

    pub fn custom_status(&self) -> Option<&str> {
        let text = self.custom_status.trim();
        if text.is_empty() { None } else { Some(text) }
    }

    pub fn container(&self) -> &str {
        let text = self.container.trim();
        if text.is_empty() { "specs" } else { text }
    }
}

/// As duas seções e a versão do arquivo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ManagedFile {
    pub version: String,
    #[serde(default)]
    pub rules: String,
    #[serde(default)]
    pub data: ManagedData,
}

impl ManagedFile {
    pub fn read(path: &Path) -> Result<Self, String> {
        let text = fs::read_to_string(path)
            .map_err(|e| format!("read {}: {e}", path.display()))?;
        toml::from_str(&text).map_err(|e| format!("invalid .managed-repo: {e}"))
    }

    /// Grava o arquivo inicial. Falha se ele já existe, para não apagar a seção 2.
    pub fn create(path: &Path, cli_version: &str) -> Result<Self, String> {
        Self::create_with(path, cli_version, None)
    }

    /// Grava o arquivo inicial com `updated_at` já preenchido, quando houver data.
    pub fn create_with(path: &Path, cli_version: &str, updated_at: Option<&str>) -> Result<Self, String> {
        if path.exists() {
            return Err(format!(".managed-repo already exists: {}", path.display()));
        }
        let file = Self {
            version: cli_version.to_string(),
            rules: COMPAT_RULES.to_string(),
            data: ManagedData {
                container: "specs".to_string(),
                updated_at: updated_at.unwrap_or("").to_string(),
                ..ManagedData::default()
            },
        };
        write_file(path, &file)?;
        Ok(file)
    }

    /// Preenche `updated_at` vazio. Um valor já gravado permanece.
    pub fn set_updated_at(path: &Path, stamp: &str) -> Result<Self, String> {
        let mut file = Self::read(path)?;
        if file.data.own_updated_at().is_some() {
            return Ok(file);
        }
        file.data.updated_at = stamp.to_string();
        write_file(path, &file)?;
        Ok(file)
    }

    /// Substitui regras e versão. Relê a seção 2 do disco e grava ela de volta.
    pub fn replace_rules(path: &Path, cli_version: &str) -> Result<Self, String> {
        let mut file = Self::read(path)?;
        file.version = cli_version.to_string();
        file.rules = COMPAT_RULES.to_string();
        write_file(path, &file)?;
        Ok(file)
    }
}

/// Verdadeiro só quando a versão do arquivo é menor que a do CLI.
pub fn needs_update(file: &ManagedFile, cli_version: &str) -> bool {
    compare_versions(&file.version, cli_version).is_lt()
}

fn write_file(path: &Path, file: &ManagedFile) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("create folder for {}: {e}", path.display()))?;
        }
    }
    let text = toml::to_string_pretty(file)
        .map_err(|e| format!("serializar .managed-repo: {e}"))?;
    fs::write(path, text).map_err(|e| format!("write {}: {e}", path.display()))
}

fn compare_versions(left: &str, right: &str) -> std::cmp::Ordering {
    let a = version_parts(left);
    let b = version_parts(right);
    let n = a.len().max(b.len());
    for i in 0..n {
        let av = a.get(i).copied().unwrap_or(0);
        let bv = b.get(i).copied().unwrap_or(0);
        match av.cmp(&bv) {
            std::cmp::Ordering::Equal => {}
            other => return other,
        }
    }
    std::cmp::Ordering::Equal
}

fn version_parts(raw: &str) -> Vec<u64> {
    raw.split('.')
        .map(|part| {
            let digits: String = part.chars().take_while(|c| c.is_ascii_digit()).collect();
            digits.parse().unwrap_or(0)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::CLI_VERSION;

    fn fixture(name: &str) -> std::path::PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures")
            .join(name)
    }

    #[test]
    fn read_complete_fixture() {
        let file = ManagedFile::read(&fixture("complete.managed-repo")).unwrap();
        assert_eq!(file.version, "0.1.0");
        assert!(file.rules.contains("antes do commit"));
        assert_eq!(
            file.data.own_updated_at(),
            Some("2026-12-11T22:00:00-03:00")
        );
        assert_eq!(file.data.prompt, "12");
        assert_eq!(file.data.container(), "tasks");
        assert_eq!(file.data.custom_status(), Some("HOLD"));
        assert_eq!(file.data.extra.get("review").map(String::as_str), Some("doing"));
    }

    #[test]
    fn read_tolerates_empty_section_2() {
        let file = ManagedFile::read(&fixture("empty-section.managed-repo")).unwrap();
        assert_eq!(file.version, "0.1.0");
        assert!(file.data.own_updated_at().is_none());
        assert!(file.data.custom_status().is_none());
        assert_eq!(file.data.container(), "specs");
        assert!(file.data.extra.is_empty());
    }

    #[test]
    fn create_round_trip_and_refuses_a_second_write() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(".managed-repo");
        let created = ManagedFile::create(&path, CLI_VERSION).unwrap();
        assert_eq!(created.version, CLI_VERSION);
        assert_eq!(created.rules, COMPAT_RULES);
        assert!(created.data.own_updated_at().is_none());
        assert_eq!(created.data.container(), "specs");

        let read = ManagedFile::read(&path).unwrap();
        assert_eq!(read, created);

        let again = ManagedFile::create(&path, CLI_VERSION);
        assert!(again.is_err());
        assert_eq!(ManagedFile::read(&path).unwrap(), created);
    }

    #[test]
    fn needs_update_compares_versions() {
        let mut file = ManagedFile::read(&fixture("old-version.managed-repo")).unwrap();
        assert!(needs_update(&file, "0.1.0"));
        file.version = "0.1.0".to_string();
        assert!(!needs_update(&file, "0.1.0"));
        file.version = "0.2.0".to_string();
        assert!(!needs_update(&file, "0.1.0"));
        file.version = "0.1".to_string();
        assert!(!needs_update(&file, "0.1.0"));
        file.version = "0.0.9".to_string();
        assert!(needs_update(&file, "0.1.0"));
        file.version = "0.1.0".to_string();
        assert!(needs_update(&file, CLI_VERSION));
    }

    #[test]
    fn rules_name_stack_and_description() {
        assert!(COMPAT_RULES.contains("rust+tauri"));
        assert!(COMPAT_RULES.contains("java21+angular19"));
        assert!(COMPAT_RULES.contains("Write `description` in a few words"));
    }
}
