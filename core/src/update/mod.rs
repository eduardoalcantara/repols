//! Atualiza a seção 1 quando a versão do arquivo é anterior à do CLI.

use std::path::{Path, PathBuf};

use crate::config::Config;
use crate::managed::{needs_update, ManagedFile};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    pub path: PathBuf,
    pub from: String,
    pub to: String,
    /// `implemented_version` vazio. A gravação troca o arquivo inteiro.
    pub fresh: bool,
}

pub fn select_paths(path: Option<&Path>, all: bool, config_path: &Path) -> Result<Vec<PathBuf>, String> {
    if path.is_some() && all {
        return Err(crate::text::provide_path_or_all_not_both().to_string());
    }
    if all {
        return Ok(Config::load_from(config_path)?.repos);
    }
    let Some(path) = path else {
        return Err(crate::text::provide_path_or_all().to_string());
    };
    if !path.is_dir() {
        return Err(crate::text::not_a_folder_label(&path.display().to_string()));
    }
    Ok(vec![crate::config::plain_path(path.canonicalize().map_err(|e| format!("path: {e}"))?)])
}

pub fn plan(paths: &[PathBuf], cli_version: &str) -> Result<Vec<Plan>, String> {
    let mut plans = Vec::new();
    for path in paths {
        let marker = path.join(".managed-repo");
        if !marker.is_file() {
            return Err(crate::text::no_managed_repo(&path.display().to_string()));
        }
        let file = ManagedFile::read(&marker)?;
        if needs_update(&file, cli_version) {
            plans.push(Plan {
                path: path.clone(),
                from: file.version,
                to: cli_version.to_string(),
                fresh: file.data.implemented_version().is_none(),
            });
        }
    }
    Ok(plans)
}

pub fn apply(plans: &[Plan], cli_version: &str) -> Result<(), String> {
    for plan in plans {
        ManagedFile::apply_version(&plan.path.join(".managed-repo"), cli_version)?;
    }
    Ok(())
}

pub fn parse_confirm(answer: &str) -> Option<bool> {
    match answer.trim() {
        "" | "0" => Some(false),
        "1" => Some(true),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn update_keeps_section_2() {
        let dir = tempfile::tempdir().unwrap();
        let repo = dir.path().join("repo");
        fs::create_dir(&repo).unwrap();
        fs::write(repo.join(".managed-repo"), include_str!("../../tests/fixtures/old-version.managed-repo")).unwrap();
        let mut before = ManagedFile::read(&repo.join(".managed-repo")).unwrap();
        before.data.implemented = true;
        before.data.implemented_version = before.version.clone();
        fs::write(repo.join(".managed-repo"), toml::to_string_pretty(&before).unwrap()).unwrap();
        assert!(needs_update(&before, "0.1.0"));

        let plans = plan(&[repo.clone()], "0.1.0").unwrap();
        assert_eq!(plans.len(), 1);
        assert_eq!(plans[0].from, "0.0.1");
        apply(&plans, "0.1.0").unwrap();

        let after = ManagedFile::read(&repo.join(".managed-repo")).unwrap();
        assert_eq!(after.version, "0.1.0");
        assert_eq!(after.data.updated_at, before.data.updated_at);
        assert_eq!(after.data.prompt, before.data.prompt);
        assert!(after.data.stack.is_empty());
        assert!(after.data.description.is_empty());
        assert!(after.data.observacao.starts_with("o modelo foi atualizado de 0.0.1 para 0.1.0 em "));
        let raw = fs::read_to_string(repo.join(".managed-repo")).unwrap();
        assert!(raw.contains("stack = \"\""));
        assert!(raw.contains("description = \"\""));
        assert!(raw.contains("llm = \"\""));
        assert!(raw.contains("observacao"));
        assert!(after.rules.contains("before the commit"));
        assert!(plan(&[repo], "0.1.0").unwrap().is_empty());
    }

    #[test]
    fn an_unimplemented_file_is_replaced() {
        let dir = tempfile::tempdir().unwrap();
        let repo = dir.path().join("repo");
        fs::create_dir(&repo).unwrap();
        fs::write(repo.join(".managed-repo"), include_str!("../../tests/fixtures/old-version.managed-repo")).unwrap();
        let plans = plan(&[repo.clone()], "0.3.0").unwrap();
        assert!(plans[0].fresh);
        apply(&plans, "0.3.0").unwrap();
        let after = ManagedFile::read(&repo.join(".managed-repo")).unwrap();
        assert_eq!(after.version, "0.3.0");
        assert!(after.data.implemented_version().is_none());
        assert!(after.data.observacao.is_empty());
        assert!(after.data.prompt.is_empty());
        assert!(after.data.updated_at.is_empty());
        assert!(after.rules.contains("set `implemented` to true"));
    }

    #[test]
    fn confirm_defaults_to_no() {
        assert_eq!(parse_confirm(""), Some(false));
        assert_eq!(parse_confirm("0"), Some(false));
        assert_eq!(parse_confirm("1"), Some(true));
        assert_eq!(parse_confirm("2"), None);
    }
}
