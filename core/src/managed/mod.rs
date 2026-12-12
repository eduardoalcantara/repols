//! Arquivo `.managed-repo`.
//!
//! A criação é [`ManagedFile::create`]. [`ManagedFile::replace_rules`] troca
//! só a seção 1 e a versão. Não há função que grave a seção 2 a partir de
//! dados do chamador. Mudar `data` na struct não grava o arquivo.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

/// Texto da seção 1. Único ponto; a atualização de regras reusa este texto.
pub const COMPAT_RULES: &str = "\
Regras de compatibilidade com o repols.

- Atualize este arquivo `.managed-repo` antes do commit, para ele entrar no mesmo commit staged. Nunca atualize depois do commit.
- Cada arquivo dentro de uma pasta de estado é uma task. A contagem é recursiva: subpastas entram na conta.
- O contêiner de tasks está em `container` (`specs` ou `tasks`). As pastas de estado são `to-do`, `doing` e `done`. Uma pasta extra só conta se `extra` mapeá-la para um desses três estados.
- Existe a feature de status customizado. A IA pergunta ao usuário se ele quer status customizado ou os padrões. As regras de cada status customizado moram neste repositório. Quando a feature estiver ativa, grave o texto curto em `custom_status`.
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
            .map_err(|e| format!("ler {}: {e}", path.display()))?;
        toml::from_str(&text).map_err(|e| format!(".managed-repo inválido: {e}"))
    }

    /// Grava o arquivo inicial. Falha se ele já existe, para não apagar a seção 2.
    pub fn create(path: &Path, cli_version: &str) -> Result<Self, String> {
        if path.exists() {
            return Err(format!(".managed-repo já existe: {}", path.display()));
        }
        let file = Self {
            version: cli_version.to_string(),
            rules: COMPAT_RULES.to_string(),
            data: ManagedData {
                container: "specs".to_string(),
                ..ManagedData::default()
            },
        };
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
                .map_err(|e| format!("criar pasta de {}: {e}", path.display()))?;
        }
    }
    let text = toml::to_string_pretty(file)
        .map_err(|e| format!("serializar .managed-repo: {e}"))?;
    fs::write(path, text).map_err(|e| format!("gravar {}: {e}", path.display()))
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
    }
}
