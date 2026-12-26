//! Domínio do repols. Sem IO: nada de sistema de arquivos, git ou terminal.

use std::path::PathBuf;

/// Versão do CLI. Única fonte, vinda do `Cargo.toml`.
pub const CLI_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Estado derivado de um repositório gerenciado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RepoStatus {
    Active,
    Late,
    Inactive,
    Forgotten,
    NoInfo,
    NoTasks,
    NotFound,
    Custom(String),
}

impl RepoStatus {
    pub fn label(&self) -> &str {
        match self {
            Self::Active => "ACTIVE",
            Self::Late => "LATE",
            Self::Inactive => "INACTIVE",
            Self::Forgotten => "FORGOTTEN",
            Self::NoInfo => "NO INFO",
            Self::NoTasks => "NO TASKS",
            Self::NotFound => "NOT FOUND",
            Self::Custom(text) => text,
        }
    }
}

/// Quantidade de tasks por estado.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TaskCounts {
    pub todo: u32,
    pub doing: u32,
    pub done: u32,
}

/// Host do remoto, ou a ausência dele.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GitHost {
    GitHub,
    GitLab,
    /// GitHub e GitLab no mesmo repo.
    Other,
    /// Remoto que não é GitHub nem GitLab.
    External,
    NoGit,
}

impl GitHost {
    pub fn sigil(self) -> &'static str {
        match self {
            Self::GitHub => "GH",
            Self::GitLab => "GL",
            Self::Other => "G2",
            Self::External => "GX",
            Self::NoGit => "G!",
        }
    }
}

/// Leitura do git de um repositório. Sem IO aqui: só o dado.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitInfo {
    pub host: GitHost,
    pub ahead: Option<u32>,
    pub behind: Option<u32>,
    pub dirty: bool,
    pub has_remote: bool,
}

/// Um repositório gerenciado e os dados derivados que a lista mostra.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManagedRepo {
    pub name: String,
    pub path: PathBuf,
    pub git: GitInfo,
    pub tasks: TaskCounts,
    pub status: RepoStatus,
    pub updated_at: Option<String>,
    /// Sigla de template. Ausente quando o repols não achou o template, ou na linha `NOT FOUND`.
    pub template: Option<TemplateSigil>,
    /// Estado do backup. Ausente na linha `NOT FOUND`.
    pub backup: Option<crate::backup::BackupState>,
    /// Categoria gravada no `.managed-repo`. Vazio significa sem categoria.
    pub category: String,
}

/// Sigla da coluna de template na lista.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TemplateSigil {
    pub text: &'static str,
    pub yellow: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_labels_are_stable() {
        assert_eq!(RepoStatus::Active.label(), "ACTIVE");
        assert_eq!(RepoStatus::NoInfo.label(), "NO INFO");
        assert_eq!(RepoStatus::NotFound.label(), "NOT FOUND");
        assert_eq!(RepoStatus::Custom("HOLD".into()).label(), "HOLD");
    }

    #[test]
    fn host_sigils() {
        assert_eq!(GitHost::GitHub.sigil(), "GH");
        assert_eq!(GitHost::GitLab.sigil(), "GL");
        assert_eq!(GitHost::Other.sigil(), "G2");
        assert_eq!(GitHost::External.sigil(), "GX");
        assert_eq!(GitHost::NoGit.sigil(), "G!");
    }

    #[test]
    fn cli_version_matches_package() {
        assert!(!CLI_VERSION.is_empty());
    }
}
