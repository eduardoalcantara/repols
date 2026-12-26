//! Monta um `ManagedRepo` a partir do arquivo, do git e das tasks.

use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::domain::{GitHost, GitInfo, ManagedRepo, RepoStatus, TaskCounts};
use crate::git::inspect;
use crate::managed::ManagedFile;
use crate::status::derive;
use crate::tasks::count;

pub fn load(path: &Path, fetch: bool) -> ManagedRepo {
    let path = crate::config::plain_path(path.canonicalize().unwrap_or_else(|_| path.to_path_buf()));
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let data = ManagedFile::read(&path.join(".managed-repo"))
        .map(|file| file.data)
        .unwrap_or_default();
    let git = inspect(&path, fetch);
    let tasks = count(&path, &data);
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let (status, updated_at) = derive(
        data.own_updated_at(),
        git.last_commit.as_deref(),
        tasks,
        data.custom_status(),
        now,
    );
    ManagedRepo {
        name,
        path,
        git: git.info,
        tasks,
        status,
        updated_at,
        template: None,
        backup: None,
        category: data.category().to_string(),
    }
}

pub fn load_all(paths: &[PathBuf], fetch: bool) -> Vec<ManagedRepo> {
    paths.iter().map(|path| load(path, fetch)).collect()
}

/// Pasta registrada que não existe mais. Sem git, tasks ou data.
pub fn not_found(path: &Path) -> ManagedRepo {
    let path = crate::config::plain_path(path.to_path_buf());
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    ManagedRepo {
        name,
        path,
        git: GitInfo {
            host: GitHost::NoGit,
            ahead: None,
            behind: None,
            dirty: false,
            has_remote: false,
        },
        tasks: TaskCounts::default(),
        status: RepoStatus::NotFound,
        updated_at: None,
        template: None,
        backup: None,
        category: String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::{GitHost, RepoStatus};
    use crate::managed::ManagedFile;
    use std::fs;
    use std::process::Command;

    #[test]
    fn missing_timestamp_uses_last_commit() {
        let dir = tempfile::tempdir().unwrap();
        let output = Command::new("git")
            .arg("-C")
            .arg(dir.path())
            .args(["init", "-b", "main"])
            .output()
            .unwrap();
        assert!(output.status.success());
        fs::write(dir.path().join("readme.md"), "a").unwrap();
        let add = Command::new("git")
            .arg("-C")
            .arg(dir.path())
            .args(["add", "readme.md"])
            .status()
            .unwrap();
        assert!(add.success());
        let commit = Command::new("git")
            .arg("-C")
            .arg(dir.path())
            .arg("-c")
            .arg("user.email=repols@example.com")
            .arg("-c")
            .arg("user.name=repols")
            .arg("-c")
            .arg("commit.gpgsign=false")
            .args(["commit", "-m", "init"])
            .output()
            .unwrap();
        assert!(commit.status.success());
        ManagedFile::create(dir.path().join(".managed-repo").as_path(), "0.1.0").unwrap();

        let repo = load(dir.path(), false);
        assert_ne!(repo.status, RepoStatus::NoInfo);
        assert!(repo.updated_at.is_some());
        assert_ne!(repo.git.host, GitHost::NoGit);
    }

    #[test]
    fn no_timestamp_and_no_git_is_no_info() {
        let dir = tempfile::tempdir().unwrap();
        let repo = load(dir.path(), false);
        assert_eq!(repo.status, RepoStatus::NoInfo);
        assert!(repo.updated_at.is_none());
        assert_eq!(repo.git.host, GitHost::NoGit);
    }

    #[test]
    fn a_loose_file_does_not_fill_the_date() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("note.txt"), "a").unwrap();
        let repo = load(dir.path(), false);
        assert_eq!(repo.status, RepoStatus::NoInfo);
        assert!(repo.updated_at.is_none());
    }

    #[test]
    fn sibling_table_cli_is_readable_without_fetch() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../table-cli");
        if !path.join(".git").exists() {
            return;
        }
        let repo = load(&path, false);
        assert_eq!(repo.name, "table-cli");
        assert_ne!(repo.git.host, GitHost::NoGit);
    }

    #[test]
    fn a_missing_path_is_not_found_without_a_date() {
        let repo = not_found(Path::new(r"D:\proj\gone"));
        assert_eq!(repo.name, "gone");
        assert_eq!(repo.status, RepoStatus::NotFound);
        assert!(repo.updated_at.is_none());
        assert_eq!(repo.tasks, TaskCounts::default());
        assert!(repo.category.is_empty());
    }

    #[test]
    fn load_reads_the_category_field() {
        let dir = tempfile::tempdir().unwrap();
        crate::managed::ManagedFile::create_with_category(
            &dir.path().join(".managed-repo"),
            "0.6.0",
            None,
            "software",
        )
        .unwrap();
        let repo = load(dir.path(), false);
        assert_eq!(repo.category, "software");
    }
}
