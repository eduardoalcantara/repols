//! Leitura do git via binário. Não abre o repositório numa IDE.
//!
//! `fetch` só entra na lista de comandos quando o chamador pede.

use std::path::Path;
use std::process::{Command, Stdio};

use crate::domain::{GitHost, GitInfo};

/// Resultado da coleta de git, mais a data do último commit para o fallback.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitSnapshot {
    pub info: GitInfo,
    pub last_commit: Option<String>,
}

pub fn inspect(path: &Path, fetch: bool) -> GitSnapshot {
    inspect_with(path, fetch, "git")
}

fn inspect_with(path: &Path, fetch: bool, git_bin: &str) -> GitSnapshot {
    if !path.join(".git").exists() {
        return GitSnapshot {
            info: GitInfo {
                host: GitHost::NoGit,
                ahead: None,
                behind: None,
                dirty: false,
                has_remote: false,
            },
            last_commit: None,
        };
    }

    if fetch {
        let _ = run(path, git_bin, &["fetch", "--quiet"]);
    }

    let dirty = run(path, git_bin, &["status", "--porcelain"])
        .map(|text| !text.is_empty())
        .unwrap_or(false);
    let urls = remote_urls(path, git_bin);
    let has_remote = !urls.is_empty();
    let host = if has_remote {
        classify_host(&urls)
    } else {
        GitHost::Other
    };
    let (ahead, behind) = ahead_behind(path, git_bin);
    let last_commit = run(path, git_bin, &["log", "-1", "--format=%cI"]);

    GitSnapshot {
        info: GitInfo {
            host,
            ahead,
            behind,
            dirty,
            has_remote,
        },
        last_commit,
    }
}

fn remote_urls(path: &Path, git_bin: &str) -> Vec<String> {
    let Some(names) = run(path, git_bin, &["remote"]) else {
        return Vec::new();
    };
    names
        .lines()
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .filter_map(|name| run(path, git_bin, &["remote", "get-url", name]))
        .collect()
}

fn classify_host(urls: &[String]) -> GitHost {
    let github = urls.iter().any(|url| is_github(url));
    let gitlab = urls.iter().any(|url| is_gitlab(url));
    match (github, gitlab) {
        (true, false) => GitHost::GitHub,
        (false, true) => GitHost::GitLab,
        (true, true) => GitHost::Other,
        (false, false) => GitHost::External,
    }
}

fn is_github(url: &str) -> bool {
    let url = url.to_ascii_lowercase();
    url.contains("github.com")
}

fn is_gitlab(url: &str) -> bool {
    let url = url.to_ascii_lowercase();
    url.contains("gitlab.com") || url.contains("://gitlab.") || url.contains("@gitlab.")
}

/// Branch, último commit e URLs. Sem fetch: quem pede rede chama [`inspect`] antes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitCard {
    pub branch: String,
    pub commit: String,
    pub remote: String,
}

pub fn card(path: &Path) -> GitCard {
    card_with(path, "git")
}

fn card_with(path: &Path, git_bin: &str) -> GitCard {
    if !path.join(".git").exists() {
        return GitCard {
            branch: String::new(),
            commit: String::new(),
            remote: String::new(),
        };
    }
    GitCard {
        branch: run(path, git_bin, &["rev-parse", "--abbrev-ref", "HEAD"]).unwrap_or_default(),
        commit: run(path, git_bin, &["log", "-1", "--format=%h %s"]).unwrap_or_default(),
        remote: remote_urls(path, git_bin).join(", "),
    }
}

pub fn host_words(host: GitHost) -> &'static str {
    crate::text::host_words(host)
}

/// Host, árvore e sincronização por extenso, na mesma frase.
pub fn describe_git(info: &GitInfo) -> String {
    if info.host == GitHost::NoGit {
        return crate::text::no_git().to_string();
    }
    let tree = if info.dirty { crate::text::dirty() } else { crate::text::clean() };
    format!("{}, {tree}, {}", host_words(info.host), sync_words(info))
}

pub fn sync_words(info: &GitInfo) -> String {
    if info.host == GitHost::NoGit || !info.has_remote {
        return crate::text::no_remote().to_string();
    }
    match (info.behind, info.ahead) {
        (Some(remote), Some(local)) => crate::text::remote_ahead(remote, local),
        _ => crate::text::no_upstream().to_string(),
    }
}

fn ahead_behind(path: &Path, git_bin: &str) -> (Option<u32>, Option<u32>) {
    if run(path, git_bin, &["rev-parse", "--abbrev-ref", "@{u}"]).is_none() {
        return (None, None);
    }
    let ahead = run(path, git_bin, &["rev-list", "--count", "@{u}..HEAD"]).and_then(|text| text.parse().ok());
    let behind = run(path, git_bin, &["rev-list", "--count", "HEAD..@{u}"]).and_then(|text| text.parse().ok());
    (ahead, behind)
}

pub(crate) fn output(path: &Path, args: &[&str]) -> Option<String> {
    run(path, "git", args)
}

/// Cria `.git` nesta pasta. A saída do `git init` fica no processo.
pub fn init_repo(path: &Path) -> Result<(), String> {
    checked(path, &["init"]).map(|_| ())
}

pub(crate) fn checked(path: &Path, args: &[&str]) -> Result<String, String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(path)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .env("GIT_TERMINAL_PROMPT", "0")
        .output()
        .map_err(|error| format!("git: {error}"))?;
    if output.status.success() {
        return Ok(String::from_utf8_lossy(&output.stdout).trim().to_string());
    }
    let err = String::from_utf8_lossy(&output.stderr).trim().to_string();
    if err.is_empty() {
        Err(crate::text::git_failed(&args.join(" ")))
    } else {
        Err(err)
    }
}

fn run(path: &Path, git_bin: &str, args: &[&str]) -> Option<String> {
    let mut cmd = if git_bin.ends_with(".cmd") || git_bin.ends_with(".bat") {
        let mut cmd = Command::new("cmd");
        cmd.arg("/D").arg("/C").arg(git_bin);
        cmd
    } else {
        Command::new(git_bin)
    };
    let output = cmd
        .arg("-C")
        .arg(path)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .env("GIT_TERMINAL_PROMPT", "0")
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::process::Command;

    fn git(dir: &Path, args: &[&str]) {
        let output = Command::new("git")
            .arg("-C")
            .arg(dir)
            .args(args)
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{args:?}\n{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }

    fn commit(dir: &Path, message: &str) {
        let output = Command::new("git")
            .arg("-C")
            .arg(dir)
            .arg("-c")
            .arg("user.email=repols@example.com")
            .arg("-c")
            .arg("user.name=repols")
            .arg("-c")
            .arg("commit.gpgsign=false")
            .args(["commit", "-m", message])
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{message}\n{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }

    #[test]
    fn without_git_dir_is_no_git() {
        let dir = tempfile::tempdir().unwrap();
        let snap = inspect(dir.path(), false);
        assert_eq!(snap.info.host, GitHost::NoGit);
        assert!(!snap.info.has_remote);
        assert!(snap.info.ahead.is_none());
        assert!(snap.last_commit.is_none());
        assert!(!snap.info.dirty);
    }

    #[test]
    fn init_repo_creates_the_git_dir() {
        let dir = tempfile::tempdir().unwrap();
        init_repo(dir.path()).unwrap();
        assert!(dir.path().join(".git").exists());
    }

    #[test]
    fn git_without_remote_is_not_no_git() {
        let dir = tempfile::tempdir().unwrap();
        git(dir.path(), &["init", "-b", "main"]);
        let snap = inspect(dir.path(), false);
        assert_ne!(snap.info.host, GitHost::NoGit);
        assert!(!snap.info.has_remote);
        assert!(snap.info.ahead.is_none());
        assert!(snap.info.behind.is_none());
        assert!(snap.last_commit.is_none());
    }

    #[test]
    fn dirty_host_and_ahead_behind_from_local_git() {
        let dir = tempfile::tempdir().unwrap();
        let bare = dir.path().join("bare");
        let repo = dir.path().join("repo");
        let other = dir.path().join("other");
        git(dir.path(), &["init", "--bare", "-b", "main", bare.to_str().unwrap()]);
        git(dir.path(), &["init", "-b", "main", repo.to_str().unwrap()]);
        fs::write(repo.join("readme.md"), "a").unwrap();
        git(&repo, &["add", "readme.md"]);
        commit(&repo, "init");

        let clean = inspect(&repo, false);
        assert!(!clean.info.dirty);
        assert!(clean.last_commit.is_some());
        assert!(clean.info.ahead.is_none());

        fs::write(repo.join("extra.txt"), "b").unwrap();
        assert!(inspect(&repo, false).info.dirty);

        git(&repo, &["remote", "add", "origin", "https://github.com/example/repo.git"]);
        let hosted = inspect(&repo, false);
        assert!(hosted.info.has_remote);
        assert_eq!(hosted.info.host, GitHost::GitHub);

        git(&repo, &["remote", "add", "lab", "https://gitlab.com/example/repo.git"]);
        assert_eq!(inspect(&repo, false).info.host, GitHost::Other);

        git(&repo, &["remote", "remove", "origin"]);
        git(&repo, &["remote", "remove", "lab"]);
        git(&repo, &["remote", "add", "origin", "https://gitlab.com/example/only.git"]);
        assert_eq!(inspect(&repo, false).info.host, GitHost::GitLab);

        git(&repo, &["remote", "remove", "origin"]);
        git(&repo, &["remote", "add", "origin", "https://codeberg.org/example/repo.git"]);
        assert_eq!(inspect(&repo, false).info.host, GitHost::External);

        git(&repo, &["remote", "set-url", "origin", bare.to_str().unwrap()]);
        git(&repo, &["add", "extra.txt"]);
        commit(&repo, "extra");
        git(&repo, &["push", "-u", "origin", "HEAD"]);
        let synced = inspect(&repo, false);
        assert_eq!(synced.info.ahead, Some(0));
        assert_eq!(synced.info.behind, Some(0));

        fs::write(repo.join("local.txt"), "c").unwrap();
        git(&repo, &["add", "local.txt"]);
        commit(&repo, "local");
        assert_eq!(inspect(&repo, false).info.ahead, Some(1));

        git(dir.path(), &["clone", bare.to_str().unwrap(), other.to_str().unwrap()]);
        fs::write(other.join("remote.txt"), "d").unwrap();
        git(&other, &["add", "remote.txt"]);
        commit(&other, "remote");
        git(&other, &["push", "origin", "HEAD"]);
        git(&repo, &["fetch"]);
        let behind = inspect(&repo, false);
        assert_eq!(behind.info.behind, Some(1));
        assert_eq!(behind.info.ahead, Some(1));
    }

    #[test]
    fn fetch_runs_only_when_asked() {
        let dir = tempfile::tempdir().unwrap();
        let repo = dir.path().join("repo");
        fs::create_dir_all(repo.join(".git")).unwrap();
        let log = dir.path().join("log.txt");
        let bat = dir.path().join("git.cmd");
        let body = format!(
            "@echo off\r\necho %*>>\"{}\"\r\nexit /b 0\r\n",
            log.display()
        );
        fs::write(&bat, body).unwrap();

        inspect_with(&repo, false, bat.to_str().unwrap());
        let without = fs::read_to_string(&log).unwrap_or_default();
        assert!(!without.contains("fetch"), "{without}");

        fs::write(&log, "").unwrap();
        inspect_with(&repo, true, bat.to_str().unwrap());
        let with = fs::read_to_string(&log).unwrap();
        assert!(with.contains("fetch"), "{with}");
    }

    #[test]
    fn words_cover_host_tree_and_sync() {
        let info = GitInfo {
            host: GitHost::GitHub,
            ahead: Some(1),
            behind: Some(2),
            dirty: true,
            has_remote: true,
        };
        assert_eq!(
            describe_git(&info),
            "GitHub, dirty (*), remote ahead 2, local ahead 1"
        );
        assert_eq!(host_words(GitHost::Other), "GitHub and GitLab");
        assert_eq!(host_words(GitHost::External), "other remote git");
        assert_eq!(describe_git(&GitInfo {
            host: GitHost::NoGit,
            ahead: None,
            behind: None,
            dirty: false,
            has_remote: false,
        }), "no git repository");
        assert_eq!(
            sync_words(&GitInfo {
                host: GitHost::GitLab,
                ahead: None,
                behind: None,
                dirty: false,
                has_remote: true,
            }),
            "no upstream branch"
        );
        assert_eq!(
            sync_words(&GitInfo {
                host: GitHost::GitLab,
                ahead: None,
                behind: None,
                dirty: false,
                has_remote: false,
            }),
            "no remote configured"
        );
    }

    #[test]
    fn card_reads_branch_commit_and_remote() {
        let dir = tempfile::tempdir().unwrap();
        let repo = dir.path().join("repo");
        git(dir.path(), &["init", "-b", "main", repo.to_str().unwrap()]);
        fs::write(repo.join("readme.md"), "a").unwrap();
        git(&repo, &["add", "readme.md"]);
        commit(&repo, "init the repo");
        git(&repo, &["remote", "add", "origin", "https://github.com/example/repo.git"]);

        let found = card(&repo);
        assert_eq!(found.branch, "main");
        assert!(found.commit.contains("init the repo"), "{}", found.commit);
        assert_eq!(found.remote, "https://github.com/example/repo.git");

        let empty = card(dir.path());
        assert!(empty.branch.is_empty());
        assert!(empty.commit.is_empty());
    }
}
