//! Template governado: achar, detectar, entregar e recusar.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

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

/// Pasta do template ao lado do `repols.json` escolhido na instalação.
pub fn beside_config(config_path: &Path) -> PathBuf {
    config_path
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join("template")
}

/// Onde baixar o template quando a pasta em uso ainda não existe.
pub fn home(config: &Config) -> PathBuf {
    home_from(config, &Config::path())
}

pub fn home_from(config: &Config, config_path: &Path) -> PathBuf {
    if let Some(path) = &config.template {
        return path.clone();
    }
    let beside = beside_config(config_path);
    if beside.is_dir() {
        return beside;
    }
    let legacy = default_dir();
    if legacy.is_dir() {
        return legacy;
    }
    if config_path.is_file() {
        beside
    } else {
        legacy
    }
}

pub const REMOTE: &str = "https://github.com/eduardoalcantara/repols-template.git";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Download {
    /// A pasta já é um repositório git.
    Present,
    Cloned,
    NoGit,
    Failed(String),
}

/// Baixa o template para `dest` quando a pasta ainda não existe.
/// Uma pasta ocupada que não é repositório git fica como está.
pub fn download_into(dest: &Path) -> Download {
    if dest.join(".git").is_dir() {
        return Download::Present;
    }
    if dest.exists() {
        return Download::Failed("the template folder exists and is not a git repository".to_string());
    }
    let Some(git) = crate::git_setup::locate_git() else {
        return Download::NoGit;
    };
    if let Some(parent) = dest.parent() {
        if let Err(error) = fs::create_dir_all(parent) {
            return Download::Failed(error.to_string());
        }
    }
    let output = Command::new(&git)
        .args(["clone", REMOTE])
        .arg(dest)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .env("GIT_TERMINAL_PROMPT", "0")
        .output();
    match output {
        Ok(output) if output.status.success() => Download::Cloned,
        Ok(output) => {
            let err = String::from_utf8_lossy(&output.stderr).trim().to_string();
            Download::Failed(if err.is_empty() {
                "git clone failed".to_string()
            } else {
                err
            })
        }
        Err(error) => Download::Failed(error.to_string()),
    }
}

pub fn git_on_path() -> bool {
    crate::git_setup::git_on_path()
}

pub fn locate(config: &Config) -> Option<PathBuf> {
    locate_from(config, &Config::path())
}

pub fn locate_from(config: &Config, config_path: &Path) -> Option<PathBuf> {
    if let Some(path) = &config.template {
        return path.is_dir().then(|| path.clone());
    }
    let beside = beside_config(config_path);
    if beside.is_dir() {
        return Some(beside);
    }
    let path = default_dir();
    path.is_dir().then_some(path)
}

/// Acha o mini-repo e tira a licença da raiz. Cada repo derivado escolhe a própria.
pub fn use_template(config: &Config) -> Result<Option<PathBuf>, String> {
    let Some(path) = locate(config) else {
        return Ok(None);
    };
    drop_license(&path)?;
    Ok(Some(path))
}

fn is_root_license(name: &std::ffi::OsStr) -> bool {
    let Some(text) = name.to_str() else {
        return false;
    };
    matches!(
        text.to_ascii_lowercase().as_str(),
        "license" | "license.md" | "_license" | "_license.md"
    )
}

/// Apaga `LICENSE`, `LICENSE.md`, `_LICENSE` e `_LICENSE.md` na raiz. Não entra em subpastas.
pub fn drop_license(folder: &Path) -> Result<(), String> {
    let read = fs::read_dir(folder).map_err(|error| format!("read {}: {error}", folder.display()))?;
    for entry in read {
        let entry = entry.map_err(|error| format!("read {}: {error}", folder.display()))?;
        if !is_root_license(&entry.file_name()) {
            continue;
        }
        let path = entry.path();
        if path.is_file() {
            fs::remove_file(&path).map_err(|error| format!("remove {}: {error}", path.display()))?;
        }
    }
    Ok(())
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
        State::Behind { .. } => TemplateSigil { text: "T^", yellow: true },
        State::Delivered { .. } => TemplateSigil { text: "T*", yellow: true },
        State::Unversioned => TemplateSigil { text: "T?", yellow: true },
        State::Unused => TemplateSigil { text: "T!", yellow: false },
    }
}

pub fn status_text(state: &State) -> (String, bool) {
    match state {
        State::Current { version } => (version.clone(), false),
        State::Delivered { repo, delivered } => {
            if repo.is_empty() {
                (format!("{delivered} {}", crate::text::not_implemented()), false)
            } else {
                (crate::text::delivered_note(repo, delivered), false)
            }
        }
        State::Behind { repo, available } => (
            crate::text::behind_note(repo, available),
            true,
        ),
        State::Unversioned => (crate::text::not_versioned().to_string(), true),
        State::Unused => (crate::text::not_used().to_string(), false),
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
            _ => Some(crate::text::reject_install()),
        },
        Purpose::Update => match state {
            State::Behind { .. } | State::Delivered { .. } => None,
            State::Unversioned | State::Unused => Some(crate::text::reject_no_version()),
            State::Current { .. } => Some(crate::text::reject_current()),
        },
    }
}

pub fn deliver(repo: &Path, template: &Path) -> Result<String, String> {
    let version = read_version(template).ok_or_else(|| crate::text::template_has_no_version().to_string())?;
    let dest = repo.join(".repols").join("template");
    if dest.exists() && !dest.join(".template-version").is_file() {
        return Err(crate::text::folder_not_created().to_string());
    }
    if dest.exists() {
        fs::remove_dir_all(&dest).map_err(|error| crate::text::remove_dir(&dest.display().to_string(), &error.to_string()))?;
    }
    drop_license(template)?;
    copy_without_git(template, &dest)?;
    ManagedFile::ensure_product_rule(&repo.join(".managed-repo"))?;
    let repols_dir = repo.join(".repols");
    let flag_file = repols_dir.join("template-update-pending");
    let _ = fs::write(flag_file, "");
    Ok(version)
}

fn copy_without_git(from: &Path, to: &Path) -> Result<(), String> {
    copy_without_git_at(from, to, true)
}

fn copy_without_git_at(from: &Path, to: &Path, root: bool) -> Result<(), String> {
    fs::create_dir_all(to).map_err(|error| format!("create {}: {error}", to.display()))?;
    let read = fs::read_dir(from).map_err(|error| format!("read {}: {error}", from.display()))?;
    for entry in read {
        let entry = entry.map_err(|error| format!("read {}: {error}", from.display()))?;
        if entry.file_name() == ".git" {
            continue;
        }
        if root && is_root_license(&entry.file_name()) {
            continue;
        }
        let target = to.join(entry.file_name());
        let kind = entry.file_type().map_err(|error| format!("read {}: {error}", entry.path().display()))?;
        if kind.is_dir() {
            copy_without_git_at(&entry.path(), &target, false)?;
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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PathMode {
    Passive,
    Copy,
    Reference,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PathPlan {
    /// A pasta já tem a estrutura. Só grava a chave.
    Save,
    /// Copia ou substitui, com `.git`, e grava a chave.
    Copy,
    /// Pasta fora da estrutura. A pergunta é `Exit` ou `Replace`.
    Ask,
    /// `--reference` e a pasta não existe.
    NotFound,
    /// `--reference` e a pasta não tem a estrutura.
    Mismatch,
    /// A cópia não tem origem.
    NoSource,
}

/// O que `repols template path` faz antes de gravar a chave.
pub fn plan_path(source: Option<&Path>, dest: &Path, mode: PathMode) -> PathPlan {
    let present = dest.exists();
    let matches = source
        .map(|folder| dest.is_dir() && same_structure(folder, dest))
        .unwrap_or_else(|| dest.is_dir() && control_structure(dest));
    match mode {
        PathMode::Reference if !present => PathPlan::NotFound,
        PathMode::Reference if matches => PathPlan::Save,
        PathMode::Reference => PathPlan::Mismatch,
        PathMode::Copy | PathMode::Passive if matches => PathPlan::Save,
        PathMode::Copy | PathMode::Passive if source.is_none() => PathPlan::NoSource,
        PathMode::Copy => PathPlan::Copy,
        PathMode::Passive if !present => PathPlan::Copy,
        PathMode::Passive => PathPlan::Ask,
    }
}

/// Presença dos caminhos da origem. O interior de `.git` não entra.
pub fn same_structure(source: &Path, dest: &Path) -> bool {
    paths_present(source, dest, true)
}

fn control_structure(dest: &Path) -> bool {
    dest.join(".git").is_dir()
        && dest.join(".template-version").is_file()
        && dest.join("template-changes.md").is_file()
}

fn paths_present(source: &Path, dest: &Path, root: bool) -> bool {
    let Ok(read) = fs::read_dir(source) else {
        return false;
    };
    for entry in read {
        let Ok(entry) = entry else {
            return false;
        };
        let Ok(kind) = entry.file_type() else {
            return false;
        };
        let target = dest.join(entry.file_name());
        if root && entry.file_name() == ".git" {
            if !target.is_dir() {
                return false;
            }
            continue;
        }
        if kind.is_symlink() {
            if !target.exists() || target.is_dir() {
                return false;
            }
        } else if kind.is_dir() {
            if !target.is_dir() || !paths_present(&entry.path(), &target, false) {
                return false;
            }
        } else if !target.is_file() {
            return false;
        }
    }
    true
}

/// Copia a árvore inteira, inclusive `.git`. Se o destino existe, o conteúdo é trocado.
pub fn copy_tree(from: &Path, to: &Path) -> Result<(), String> {
    if to.is_dir() {
        let read = fs::read_dir(to).map_err(|error| format!("read {}: {error}", to.display()))?;
        for entry in read {
            let entry = entry.map_err(|error| format!("read {}: {error}", to.display()))?;
            remove_tree(&entry.path())?;
        }
    } else if to.exists() {
        remove_tree(to)?;
    }
    drop_license(from)?;
    copy_all(from, to)
}

fn copy_all(from: &Path, to: &Path) -> Result<(), String> {
    copy_all_at(from, to, true)
}

fn copy_all_at(from: &Path, to: &Path, root: bool) -> Result<(), String> {
    fs::create_dir_all(to).map_err(|error| format!("create {}: {error}", to.display()))?;
    let read = fs::read_dir(from).map_err(|error| format!("read {}: {error}", from.display()))?;
    for entry in read {
        let entry = entry.map_err(|error| format!("read {}: {error}", from.display()))?;
        if root && is_root_license(&entry.file_name()) {
            continue;
        }
        let target = to.join(entry.file_name());
        let kind = entry.file_type().map_err(|error| format!("read {}: {error}", entry.path().display()))?;
        if kind.is_dir() && !kind.is_symlink() {
            copy_all_at(&entry.path(), &target, false)?;
        } else {
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent).map_err(|error| format!("create {}: {error}", parent.display()))?;
            }
            fs::copy(entry.path(), &target).map_err(|error| format!("copy {}: {error}", entry.path().display()))?;
        }
    }
    Ok(())
}

fn remove_tree(path: &Path) -> Result<(), String> {
    let meta = fs::symlink_metadata(path).map_err(|error| format!("read {}: {error}", path.display()))?;
    if meta.is_dir() && !meta.file_type().is_symlink() {
        let read = fs::read_dir(path).map_err(|error| format!("read {}: {error}", path.display()))?;
        for entry in read {
            let entry = entry.map_err(|error| format!("read {}: {error}", path.display()))?;
            remove_tree(&entry.path())?;
        }
        fs::remove_dir(path).map_err(|error| format!("remove {}: {error}", path.display()))
    } else {
        let mut perms = meta.permissions();
        if perms.readonly() {
            perms.set_readonly(false);
            let _ = fs::set_permissions(path, perms);
        }
        fs::remove_file(path).map_err(|error| format!("remove {}: {error}", path.display()))
    }
}

pub fn write_template_path(config_path: &Path, folder: &Path) -> Result<(), String> {
    let mut config = Config::load_from(config_path)?;
    config.set_template(folder);
    config.save_to(config_path)
}

pub fn clear_template_path(config_path: &Path) -> Result<(), String> {
    let mut config = Config::load_from(config_path)?;
    config.clear_template();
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
        assert_eq!(
            status_text(&State::Delivered { repo: String::new(), delivered: "1.0.0".into() }),
            ("1.0.0 (not implemented)".to_string(), false)
        );
        assert_eq!(detect(&repo, "1.2.0"), State::Current { version: "1.2.0".into() });
        assert_eq!(sigil(&State::Unversioned).text, "T?");
        assert_eq!(sigil(&State::Behind { repo: "1".into(), available: "2".into() }).text, "T^");
        assert!(sigil(&State::Behind { repo: "1".into(), available: "2".into() }).yellow);
        assert_eq!(
            sigil(&State::Delivered { repo: "1".into(), delivered: "2".into() }).text,
            "T*"
        );
        assert!(sigil(&State::Delivered { repo: "1".into(), delivered: "2".into() }).yellow);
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
        let marker = repo.join(".managed-repo");
        let mut file = ManagedFile::create(&marker, "0.6.0").unwrap();
        file.rules = "Compatibility rules for repols.\n".to_string();
        file.data.description = "kept".to_string();
        fs::write(&marker, toml::to_string_pretty(&file).unwrap()).unwrap();

        let version = deliver(&repo, &template).unwrap();
        let written = ManagedFile::read(&marker).unwrap();
        assert_eq!(written.rules.matches("end product you created").count(), 1);
        assert_eq!(written.data.description, "kept");
        assert_eq!(written.version, "0.6.0");
        assert_eq!(version, "1.2.0");
        let dest = repo.join(".repols").join("template");
        assert!(dest.join("docs").join("_readme.md").is_file());
        assert!(!dest.join(".git").exists());
        assert!(repo.join(".repols").join("template-update-pending").is_file());

        for name in ["LICENSE", "LICENSE.md", "_LICENSE", "_LICENSE.md"] {
            fs::write(template.join(name), "mit").unwrap();
        }
        fs::write(template.join("docs").join("LICENSE.md"), "keep").unwrap();
        deliver(&repo, &template).unwrap();
        for name in ["LICENSE", "LICENSE.md", "_LICENSE", "_LICENSE.md"] {
            assert!(!template.join(name).exists(), "{name} ficou no mini-repo");
            assert!(!dest.join(name).exists(), "{name} foi para .repols/template");
        }
        assert_eq!(fs::read_to_string(dest.join("docs").join("LICENSE.md")).unwrap(), "keep");
        let again = ManagedFile::read(&marker).unwrap();
        assert_eq!(again.rules.matches("end product you created").count(), 1);
        assert_eq!(again.data.description, "kept");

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

    fn mini(path: &Path, head: &str) {
        fs::create_dir_all(path.join(".git")).unwrap();
        fs::write(path.join(".git").join("HEAD"), head).unwrap();
        fs::write(path.join(".template-version"), "1.0.0\n").unwrap();
        fs::write(path.join("template-changes.md"), "# changes\n").unwrap();
        fs::create_dir_all(path.join("docs")).unwrap();
        fs::write(path.join("docs").join("_readme.md"), "a").unwrap();
    }

    #[test]
    fn path_keeps_a_matching_folder_and_copies_the_git() {
        let dir = tempfile::tempdir().unwrap();
        let source = dir.path().join("source");
        let dest = dir.path().join("dest");
        let other = dir.path().join("other");
        mini(&source, "source\n");
        mini(&dest, "dest\n");
        fs::write(dest.join("extra.md"), "keep").unwrap();

        assert!(same_structure(&source, &dest));
        assert_eq!(plan_path(Some(&source), &dest, PathMode::Copy), PathPlan::Save);
        assert_eq!(plan_path(Some(&source), &dest, PathMode::Passive), PathPlan::Save);
        assert_eq!(plan_path(Some(&source), &other, PathMode::Passive), PathPlan::Copy);
        assert_eq!(plan_path(Some(&source), &other, PathMode::Reference), PathPlan::NotFound);

        copy_tree(&source, &other).unwrap();
        assert_eq!(fs::read_to_string(other.join(".git").join("HEAD")).unwrap(), "source\n");
        assert!(other.join("docs").join("_readme.md").is_file());

        fs::remove_file(dest.join("docs").join("_readme.md")).unwrap();
        assert_eq!(plan_path(Some(&source), &dest, PathMode::Passive), PathPlan::Ask);
        assert_eq!(plan_path(Some(&source), &dest, PathMode::Copy), PathPlan::Copy);
        assert_eq!(plan_path(Some(&source), &dest, PathMode::Reference), PathPlan::Mismatch);
        copy_tree(&source, &dest).unwrap();
        assert_eq!(fs::read_to_string(dest.join(".git").join("HEAD")).unwrap(), "source\n");
        assert!(!dest.join("extra.md").exists());
        assert!(!dest.join("notes").exists());
    }

    #[test]
    fn path_without_a_source_only_accepts_the_control_files() {
        let dir = tempfile::tempdir().unwrap();
        let dest = dir.path().join("dest");
        let bare = dir.path().join("bare");
        mini(&dest, "x\n");
        fs::create_dir_all(&bare).unwrap();
        fs::write(bare.join("readme.md"), "no").unwrap();

        assert_eq!(plan_path(None, &dest, PathMode::Reference), PathPlan::Save);
        assert_eq!(plan_path(None, &dest, PathMode::Copy), PathPlan::Save);
        assert_eq!(plan_path(None, &bare, PathMode::Passive), PathPlan::NoSource);
        assert_eq!(plan_path(None, &bare, PathMode::Reference), PathPlan::Mismatch);
        assert_eq!(plan_path(None, &dir.path().join("missing"), PathMode::Copy), PathPlan::NoSource);
        assert_eq!(plan_path(None, &dir.path().join("missing"), PathMode::Reference), PathPlan::NotFound);
    }

    #[test]
    fn clearing_the_template_path_leaves_the_folder() {
        let dir = tempfile::tempdir().unwrap();
        let config_path = dir.path().join("repols.json");
        let folder = dir.path().join("mine");
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("keep.txt"), "stay").unwrap();
        write_template_path(&config_path, &folder).unwrap();
        let loaded = Config::load_from(&config_path).unwrap();
        assert_eq!(loaded.template.as_deref(), Some(folder.as_path()));
        clear_template_path(&config_path).unwrap();
        assert!(Config::load_from(&config_path).unwrap().template.is_none());
        assert_eq!(fs::read_to_string(folder.join("keep.txt")).unwrap(), "stay");
    }

    #[test]
    fn locate_prefers_the_folder_beside_the_config() {
        let dir = tempfile::tempdir().unwrap();
        let config_path = dir.path().join("repols.json");
        fs::write(&config_path, "{}\n").unwrap();
        let beside = dir.path().join("template");
        fs::create_dir_all(&beside).unwrap();
        let config = Config::default();
        assert_eq!(beside_config(&config_path), beside);
        assert_eq!(locate_from(&config, &config_path).as_deref(), Some(beside.as_path()));
        assert_eq!(home_from(&config, &config_path), beside);
    }
}
