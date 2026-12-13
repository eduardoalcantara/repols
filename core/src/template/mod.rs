//! Template governado: achar, detectar, entregar e recusar.

use std::fs;
use std::path::{Path, PathBuf};

use crate::config::Config;
use crate::domain::TemplateSigil;
use crate::git;
use crate::managed::{self, ManagedFile};

const FILES: [&str; 9] = [
    "scripts/validation/validate-structure.ps1",
    "scripts/validation/validate-structure.sh",
    "flow.md",
    "rules.md",
    "rules-scripts.md",
    "spec-root.md",
    "spec-template.md",
    "status.md",
    "timeline.md",
];

const DIRS: [&str; 4] = ["core", "docs", "specs", "scripts"];

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum State {
    /// `template_version` igual à versão em uso.
    Current { version: String },
    /// A versão em uso já está em `.repols/template/` e a IA ainda não aplicou.
    Delivered { repo: String, delivered: String },
    /// `template_version` menor, sem entrega da versão em uso.
    Behind { repo: String, available: String },
    /// Campo vazio e a árvore parece o template.
    Unversioned,
    /// Campo vazio e falta algum item da comparação.
    Unused,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Info {
    pub path: PathBuf,
    pub version: Option<String>,
    pub head: Option<String>,
    pub short: Option<String>,
    pub remote: Option<String>,
    pub dirty: bool,
    /// O HEAD andou e `.template-version` não está nesse commit.
    pub version_lag: bool,
}

pub fn default_dir() -> PathBuf {
    dirs::data_local_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("repols")
        .join("template")
}

pub fn locate(config: &Config) -> Option<PathBuf> {
    if let Some(path) = &config.template {
        return path.is_dir().then(|| path.clone());
    }
    let path = default_dir();
    path.is_dir().then_some(path)
}

pub fn read_version(path: &Path) -> Option<String> {
    let text = fs::read_to_string(path.join(".template-version")).ok()?;
    let line = text.lines().next().unwrap_or("").trim();
    if line.is_empty() { None } else { Some(line.to_string()) }
}

pub fn info(path: &Path) -> Info {
    let head = git::output(path, &["rev-parse", "HEAD"]);
    let version_commit = git::output(path, &["log", "-1", "--format=%H", "--", ".template-version"]);
    let version_lag = match (&head, &version_commit) {
        (Some(head), Some(versioned)) => head != versioned,
        (Some(_), None) => true,
        _ => false,
    };
    Info {
        path: path.to_path_buf(),
        version: read_version(path),
        head,
        short: git::output(path, &["rev-parse", "--short", "HEAD"]),
        remote: remote_url(path),
        dirty: git::output(path, &["status", "--porcelain"]).is_some_and(|text| !text.is_empty()),
        version_lag,
    }
}

fn remote_url(path: &Path) -> Option<String> {
    let names = git::output(path, &["remote"])?;
    let origin = names.lines().map(str::trim).find(|name| *name == "origin");
    let name = origin.or_else(|| names.lines().map(str::trim).find(|name| !name.is_empty()))?;
    git::output(path, &["remote", "get-url", name])
}

/// SHA do HEAD no remoto. `Ok(None)` quando o template não tem remoto.
pub fn remote_head(path: &Path) -> Result<Option<String>, String> {
    let Some(names) = git::output(path, &["remote"]) else {
        return Ok(None);
    };
    let origin = names.lines().map(str::trim).find(|name| *name == "origin");
    let Some(name) = origin.or_else(|| names.lines().map(str::trim).find(|name| !name.is_empty())) else {
        return Ok(None);
    };
    let text = git::checked(path, &["ls-remote", name, "HEAD"])?;
    Ok(text.split_whitespace().next().map(str::to_string))
}

pub fn pull(path: &Path) -> Result<(), String> {
    git::checked(path, &["pull", "--ff-only"]).map(|_| ())
}

pub fn detect(repo: &Path, in_use: &str) -> State {
    let data = ManagedFile::read(&repo.join(".managed-repo"))
        .map(|file| file.data)
        .unwrap_or_default();
    let field = data.template_version().unwrap_or("").to_string();
    let delivered = read_version(&repo.join(".repols").join("template"));
    if !field.is_empty() && managed::compare_versions(&field, in_use).is_eq() {
        return State::Current { version: field };
    }
    if delivered.as_deref() == Some(in_use) && (field.is_empty() || managed::compare_versions(&field, in_use).is_lt()) {
        return State::Delivered {
            repo: field,
            delivered: in_use.to_string(),
        };
    }
    if !field.is_empty() && managed::compare_versions(&field, in_use).is_lt() {
        return State::Behind {
            repo: field,
            available: in_use.to_string(),
        };
    }
    if !field.is_empty() {
        return State::Current { version: field };
    }
    if looks_like(repo) {
        State::Unversioned
    } else {
        State::Unused
    }
}

fn looks_like(repo: &Path) -> bool {
    FILES.iter().all(|file| repo.join(file).is_file()) && DIRS.iter().all(|dir| repo.join(dir).is_dir())
}

pub fn sigil(state: &State) -> TemplateSigil {
    match state {
        State::Current { .. } => TemplateSigil { text: "T", yellow: false },
        State::Delivered { .. } | State::Behind { .. } => TemplateSigil { text: "T^", yellow: true },
        State::Unversioned => TemplateSigil { text: "T?", yellow: true },
        State::Unused => TemplateSigil { text: "T!", yellow: false },
    }
}

pub fn status_text(state: &State) -> (String, bool) {
    match state {
        State::Current { version } => (version.clone(), false),
        State::Delivered { repo, delivered } => {
            let text = if repo.is_empty() {
                format!("{delivered} delivered in .repols/template")
            } else {
                format!("{repo} ({delivered} delivered in .repols/template)")
            };
            (text, false)
        }
        State::Behind { repo, available } => (
            format!("{repo} (update to {available} available)"),
            true,
        ),
        State::Unversioned => ("not versioned (looks like the template)".to_string(), true),
        State::Unused => ("not used".to_string(), false),
    }
}

pub enum Purpose {
    Install,
    Update,
}

pub fn reject_purpose(state: &State, purpose: Purpose) -> Option<&'static str> {
    match purpose {
        Purpose::Install => match state {
            State::Unversioned | State::Unused => None,
            _ => Some("this repository already has a template version. Use `repols template update`."),
        },
        Purpose::Update => match state {
            State::Behind { .. } | State::Delivered { .. } => None,
            State::Unversioned | State::Unused => {
                Some("this repository has no template version. Use `repols template install`.")
            }
            State::Current { .. } => Some("the template in this repository is already current."),
        },
    }
}

pub fn deliver(repo: &Path, template: &Path) -> Result<String, String> {
    let version = read_version(template).ok_or_else(|| "the template has no .template-version".to_string())?;
    let dest = repo.join(".repols").join("template");
    if dest.exists() && !dest.join(".template-version").is_file() {
        return Err("the folder was not created by repols".to_string());
    }
    if dest.exists() {
        fs::remove_dir_all(&dest).map_err(|error| format!("remove {}: {error}", dest.display()))?;
    }
    copy_without_git(template, &dest)?;
    Ok(version)
}

fn copy_without_git(from: &Path, to: &Path) -> Result<(), String> {
    fs::create_dir_all(to).map_err(|error| format!("create {}: {error}", to.display()))?;
    let read = fs::read_dir(from).map_err(|error| format!("read {}: {error}", from.display()))?;
    for entry in read {
        let entry = entry.map_err(|error| format!("read {}: {error}", from.display()))?;
        if entry.file_name() == ".git" {
            continue;
        }
        let target = to.join(entry.file_name());
        let kind = entry.file_type().map_err(|error| format!("read {}: {error}", entry.path().display()))?;
        if kind.is_dir() {
            copy_without_git(&entry.path(), &target)?;
        } else {
            fs::copy(entry.path(), &target).map_err(|error| format!("copy {}: {error}", entry.path().display()))?;
        }
    }
    Ok(())
}

/// Grava o HEAD visto. Não mexe no resto do config.
pub fn remember_head(config_path: &Path, head: &str) -> Result<(), String> {
    let mut config = Config::load_from(config_path)?;
    if config.template_seen_head.as_deref() == Some(head) {
        return Ok(());
    }
    config.template_seen_head = Some(head.to_string());
    config.save_to(config_path)
}

pub fn record_decline(config_path: &Path, repo: &Path, version: &str) -> Result<(), String> {
    let mut config = Config::load_from(config_path)?;
    config.decline_template(repo, version);
    config.save_to(config_path)
}

pub fn clear_decline(config_path: &Path, repo: &Path) -> Result<(), String> {
    let mut config = Config::load_from(config_path)?;
    config.clear_template_decline(repo);
    config.save_to(config_path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use std::process::Command;

    fn place_markers(repo: &Path, skip_dir: bool) {
        for file in FILES {
            let path = repo.join(file);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, "x").unwrap();
        }
        if !skip_dir {
            for dir in DIRS {
                fs::create_dir_all(repo.join(dir)).unwrap();
            }
        }
    }

    fn write_managed(repo: &Path, version: &str) {
        let mut data = crate::managed::ManagedData::default();
        data.template_version = version.to_string();
        let file = ManagedFile {
            version: "0.2.0".to_string(),
            rules: String::new(),
            data,
        };
        fs::write(repo.join(".managed-repo"), toml::to_string_pretty(&file).unwrap()).unwrap();
    }

    fn git(dir: &Path, args: &[&str]) {
        let output = Command::new("git").arg("-C").arg(dir).args(args).output().unwrap();
        assert!(output.status.success(), "{args:?}\n{}", String::from_utf8_lossy(&output.stderr));
    }

    #[test]
    fn five_states_and_a_missing_folder() {
        let dir = tempfile::tempdir().unwrap();
        let repo = dir.path().join("repo");
        fs::create_dir_all(&repo).unwrap();
        assert_eq!(detect(&repo, "1.2.0"), State::Unused);

        place_markers(&repo, true);
        assert_eq!(detect(&repo, "1.2.0"), State::Unused, "falta uma pasta");

        for folder in DIRS {
            fs::create_dir_all(repo.join(folder)).unwrap();
        }
        assert_eq!(detect(&repo, "1.2.0"), State::Unversioned);

        write_managed(&repo, "1.1.0");
        assert_eq!(
            detect(&repo, "1.2.0"),
            State::Behind { repo: "1.1.0".into(), available: "1.2.0".into() }
        );

        fs::create_dir_all(repo.join(".repols").join("template")).unwrap();
        fs::write(repo.join(".repols").join("template").join(".template-version"), "1.2.0\n").unwrap();
        assert_eq!(
            detect(&repo, "1.2.0"),
            State::Delivered { repo: "1.1.0".into(), delivered: "1.2.0".into() }
        );

        write_managed(&repo, "1.2.0");
        assert_eq!(detect(&repo, "1.2.0"), State::Current { version: "1.2.0".into() });
        assert_eq!(sigil(&State::Unversioned).text, "T?");
        assert!(sigil(&State::Behind { repo: "1".into(), available: "2".into() }).yellow);
        assert!(!sigil(&State::Unused).yellow);
    }

    #[test]
    fn deliver_copies_without_git_and_refuses_a_foreign_folder() {
        let dir = tempfile::tempdir().unwrap();
        let template = dir.path().join("template");
        let repo = dir.path().join("repo");
        fs::create_dir_all(template.join(".git")).unwrap();
        fs::create_dir_all(template.join("docs")).unwrap();
        fs::write(template.join(".template-version"), "1.2.0\n").unwrap();
        fs::write(template.join(".git").join("HEAD"), "ref: refs/heads/main\n").unwrap();
        fs::write(template.join("docs").join("_readme.md"), "a").unwrap();
        fs::create_dir_all(&repo).unwrap();

        let version = deliver(&repo, &template).unwrap();
        assert_eq!(version, "1.2.0");
        let dest = repo.join(".repols").join("template");
        assert!(dest.join("docs").join("_readme.md").is_file());
        assert!(!dest.join(".git").exists());

        fs::remove_file(dest.join(".template-version")).unwrap();
        let error = deliver(&repo, &template).unwrap_err();
        assert!(error.contains("not created by repols"), "{error}");
    }

    #[test]
    fn decline_returns_when_the_version_grows() {
        let dir = tempfile::tempdir().unwrap();
        let config_path = dir.path().join("repols.json");
        let repo = Path::new(r"D:\proj\cast");
        record_decline(&config_path, repo, "1.0.0").unwrap();
        let config = Config::load_from(&config_path).unwrap();
        assert!(config.template_declined(repo, "1.0.0"));
        assert!(!config.template_declined(repo, "1.1.0"));
        clear_decline(&config_path, repo).unwrap();
        assert!(Config::load_from(&config_path).unwrap().template_declined.is_empty());
    }

    #[test]
    fn install_and_update_reject_the_wrong_state() {
        let behind = State::Behind { repo: "1.0.0".into(), available: "1.1.0".into() };
        assert!(reject_purpose(&behind, Purpose::Install).is_some());
        assert!(reject_purpose(&behind, Purpose::Update).is_none());
        assert!(reject_purpose(&State::Unused, Purpose::Update).unwrap().contains("install"));
        assert!(reject_purpose(&State::Unversioned, Purpose::Install).is_none());
        assert!(reject_purpose(&State::Current { version: "1".into() }, Purpose::Update).is_some());
    }

    #[test]
    fn pull_fast_forward_from_a_local_remote() {
        let dir = tempfile::tempdir().unwrap();
        let bare = dir.path().join("bare");
        let template = dir.path().join("template");
        let other = dir.path().join("other");
        git(dir.path(), &["init", "--bare", "-b", "main", bare.to_str().unwrap()]);
        git(dir.path(), &["clone", bare.to_str().unwrap(), template.to_str().unwrap()]);
        fs::write(template.join(".template-version"), "1.0.0\n").unwrap();
        git(&template, &["add", "."]);
        git(&template, &["-c", "user.email=repols@example.com", "-c", "user.name=repols", "-c", "commit.gpgsign=false", "commit", "-m", "init"]);
        git(&template, &["push", "-u", "origin", "HEAD"]);

        git(dir.path(), &["clone", bare.to_str().unwrap(), other.to_str().unwrap()]);
        fs::write(other.join("notes.md"), "n").unwrap();
        git(&other, &["add", "notes.md"]);
        git(&other, &["-c", "user.email=repols@example.com", "-c", "user.name=repols", "-c", "commit.gpgsign=false", "commit", "-m", "notes"]);
        git(&other, &["push", "origin", "HEAD"]);

        let before = info(&template);
        assert!(!before.dirty);
        assert_eq!(before.version.as_deref(), Some("1.0.0"));
        let remote = remote_head(&template).unwrap().unwrap();
        assert_ne!(before.head.as_deref(), Some(remote.as_str()));
        pull(&template).unwrap();
        let after = info(&template);
        assert_eq!(after.head.as_deref(), Some(remote.as_str()));
        assert!(template.join("notes.md").is_file());
    }
}
