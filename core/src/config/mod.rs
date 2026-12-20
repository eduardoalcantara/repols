//! Configuração do repols: a lista de repositórios gerenciados.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Declined {
    pub path: PathBuf,
    pub version: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Config {
    pub repos: Vec<PathBuf>,
    /// Outro caminho de template, para quem desenvolve.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub template: Option<PathBuf>,
    /// Último commit do template já mostrado.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub template_seen_head: Option<String>,
    /// Recusa da pergunta de template, por repo e versão.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub template_declined: Vec<Declined>,
    /// Ferramenta de `repols open <repo>`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub opener: Option<String>,
    /// Executável de cada ferramenta, quando ela não está no PATH.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub opener_paths: BTreeMap<String, PathBuf>,
    /// Idioma da tela: `en` ou `pt-br`. Vazio pede a escolha.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
    /// Nota do usuário, por caminho do repositório.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub user_notes: BTreeMap<String, String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            repos: Vec::new(),
            template: None,
            template_seen_head: None,
            template_declined: Vec::new(),
            opener: None,
            opener_paths: BTreeMap::new(),
            lang: None,
            user_notes: BTreeMap::new(),
        }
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
        let text = fs::read_to_string(path).map_err(|e| crate::text::read_config(&e.to_string()))?;
        serde_json::from_str(&text).map_err(|e| crate::text::invalid_config(&e.to_string()))
    }

    pub fn save(&self) -> Result<(), String> {
        self.save_to(&Self::path())
    }

    pub fn save_to(&self, path: &Path) -> Result<(), String> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| crate::text::create_config_folder(&e.to_string()))?;
        }
        let text = serde_json::to_string_pretty(self).map_err(|e| crate::text::serialize_config(&e.to_string()))?;
        fs::write(path, text + "\n").map_err(|e| crate::text::write_config(&e.to_string()))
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

    pub fn remove(&mut self, path: &Path) -> bool {
        let before = self.repos.len();
        self.repos.retain(|repo| repo != path);
        let removed = self.repos.len() != before;
        if removed {
            self.clear_user_note(path);
        }
        removed
    }

    pub fn user_note(&self, path: &Path) -> &str {
        let wanted = plain_path(path.to_path_buf());
        self.user_notes
            .iter()
            .find(|(key, _)| same_path(Path::new(key), &wanted))
            .map(|(_, value)| value.as_str())
            .unwrap_or("")
    }

    pub fn set_user_note(&mut self, path: &Path, text: &str) {
        self.clear_user_note(path);
        let text = text.trim();
        if text.is_empty() {
            return;
        }
        let key = plain_path(path.to_path_buf()).to_string_lossy().into_owned();
        self.user_notes.insert(key, text.to_string());
    }

    pub fn clear_user_note(&mut self, path: &Path) {
        let wanted = plain_path(path.to_path_buf());
        self.user_notes.retain(|key, _| !same_path(Path::new(key), &wanted));
    }

    /// Caminhos do registro que não existem ou não contêm .managed-repo.
    pub fn missing(&self) -> Vec<PathBuf> {
        self.repos
            .iter()
            .filter(|path| !path.join(".managed-repo").is_file())
            .cloned()
            .collect()
    }

    pub fn template_declined(&self, path: &Path, version: &str) -> bool {
        self.template_declined
            .iter()
            .any(|item| same_path(&item.path, path) && item.version == version)
    }

    pub fn decline_template(&mut self, path: &Path, version: &str) {
        let path = plain_path(path.to_path_buf());
        self.template_declined.retain(|item| !same_path(&item.path, &path));
        self.template_declined.push(Declined {
            path,
            version: version.to_string(),
        });
    }

    pub fn clear_template_decline(&mut self, path: &Path) {
        let path = plain_path(path.to_path_buf());
        self.template_declined.retain(|item| !same_path(&item.path, &path));
    }

    pub fn set_template(&mut self, path: &Path) {
        self.template = Some(plain_path(path.to_path_buf()));
    }

    pub fn clear_template(&mut self) {
        self.template = None;
    }
}

pub(crate) fn same_path(left: &Path, right: &Path) -> bool {
    let left = plain_path(left.to_path_buf());
    let right = plain_path(right.to_path_buf());
    if left == right {
        return true;
    }
    cfg!(windows) && left.to_string_lossy().eq_ignore_ascii_case(&right.to_string_lossy())
}

fn config_dir() -> PathBuf {
    dirs::config_dir().unwrap_or_else(|| PathBuf::from("."))
}

/// `canonicalize` no Windows devolve `\\?\`. A lista mostra o caminho normal.
pub fn plain_path(path: PathBuf) -> PathBuf {
    let text = path.to_string_lossy();
    if let Some(rest) = text.strip_prefix(r"\\?\UNC\") {
        return PathBuf::from(format!(r"\\{rest}"));
    }
    if let Some(rest) = text.strip_prefix(r"\\?\") {
        return PathBuf::from(rest);
    }
    path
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
        assert!(config.remove(Path::new("D:/proj/a")));
        assert!(!config.remove(Path::new("D:/proj/a")));
        assert_eq!(config.repos, vec![PathBuf::from("D:/proj/b")]);
    }

    #[test]
    fn missing_is_a_registered_path_that_is_not_a_folder_or_has_no_managed_repo() {
        let dir = tempfile::tempdir().unwrap();
        let present = dir.path().join("here");
        std::fs::create_dir(&present).unwrap();
        std::fs::write(present.join(".managed-repo"), "version = \"0.4.0\"\n").unwrap();
        let empty = dir.path().join("empty");
        std::fs::create_dir(&empty).unwrap();
        let gone = dir.path().join("gone");
        let mut config = Config::default();
        config.add(present);
        config.add(empty.clone());
        config.add(gone.clone());
        assert_eq!(config.missing(), vec![empty, gone]);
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

    #[test]
    fn plain_path_drops_the_verbatim_prefix() {
        assert_eq!(
            plain_path(PathBuf::from(r"\\?\D:\proj\cars")).to_string_lossy(),
            r"D:\proj\cars"
        );
        assert_eq!(
            plain_path(PathBuf::from(r"\\?\UNC\server\share")).to_string_lossy(),
            r"\\server\share"
        );
        assert_eq!(plain_path(PathBuf::from(r"D:\proj\cars")).to_string_lossy(), r"D:\proj\cars");
    }

    #[test]
    fn an_old_file_loads_without_template_fields() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("repols.json");
        fs::write(&path, "{\n  \"repos\": [\"D:/proj/a\"]\n}\n").unwrap();
        let loaded = Config::load_from(&path).unwrap();
        assert!(loaded.template.is_none());
        assert!(loaded.template_seen_head.is_none());
        assert!(loaded.template_declined.is_empty());
        assert!(loaded.opener.is_none());
        assert!(loaded.opener_paths.is_empty());
        assert!(loaded.lang.is_none());
        assert!(loaded.user_notes.is_empty());
        assert_eq!(loaded.repos, vec![PathBuf::from("D:/proj/a")]);
    }

    #[test]
    fn a_user_note_is_saved_replaced_and_cleared_with_the_repo() {
        let mut config = Config::default();
        let repo = Path::new(r"D:\proj\cast");
        config.add(repo.to_path_buf());
        config.set_user_note(repo, "  primeira  ");
        assert_eq!(config.user_note(repo), "primeira");
        config.set_user_note(repo, "segunda");
        assert_eq!(config.user_note(repo), "segunda");
        assert!(config.remove(repo));
        assert_eq!(config.user_note(repo), "");
        config.add(repo.to_path_buf());
        config.set_user_note(repo, "volta");
        config.clear_user_note(repo);
        assert_eq!(config.user_note(repo), "");
        assert!(config.user_notes.is_empty());
    }

    #[test]
    fn lang_is_saved_and_loaded() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("repols.json");
        let mut config = Config::default();
        config.lang = Some("pt-br".to_string());
        config.save_to(&path).unwrap();
        let loaded = Config::load_from(&path).unwrap();
        assert_eq!(loaded.lang.as_deref(), Some("pt-br"));
    }

    #[test]
    fn a_decline_is_one_version_and_clears() {
        let mut config = Config::default();
        let repo = Path::new(r"D:\proj\cast");
        config.decline_template(repo, "1.0.0");
        assert!(config.template_declined(repo, "1.0.0"));
        assert!(!config.template_declined(repo, "1.1.0"));
        config.decline_template(repo, "1.1.0");
        assert_eq!(config.template_declined.len(), 1);
        assert!(config.template_declined(repo, "1.1.0"));
        config.clear_template_decline(repo);
        assert!(config.template_declined.is_empty());
    }
}
