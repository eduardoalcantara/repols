//! Arquivo `.managed-repo`.
//!
//! A criação é [`ManagedFile::create`]. [`ManagedFile::replace_rules`] troca
//! a seção 1 e a versão, e anota a troca em `observacao`. [`ManagedFile::set_updated_at`]
//! preenche `updated_at` quando o campo está vazio e preserva o resto da seção 2.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

/// Regra gravada na entrega do template. A IA do repo é quem sabe se o produto já existe.
pub const PRODUCT_RULE: &str = "\
- You know whether this repository is new or already has end product you created. If it is new, new product belongs in `core/`. If it already has end product, decide what of the existing content moves to `core/`. Do not move or alter child repositories (folders with their own `.git`); treat them as autonomous unless the user explicitly asks to move them. Update the folder and file references those moves require, in the objects you move and in the objects you leave in place. Show that plan and apply it only after a yes.
";

/// Texto da seção 1. Único ponto; a atualização de regras reusa este texto.
pub const COMPAT_RULES: &str = "\
Compatibility rules for repols.

- Update this `.managed-repo` file before the commit, so it lands in the same staged commit. Never update it after the commit.
- Each file inside a state folder is a task. The count is recursive: subfolders count. A file named readme.md does not count.
- The task container is `container` (`specs` or `tasks`). The state folders are `to-do`, `doing` and `done`. An extra folder counts only when `extra` maps it to one of those three states.
- Custom status is a feature. The AI asks the user whether they want a custom status or the defaults. The rules for each custom status live in this repository. When the feature is on, write the short text in `custom_status`.
- Write `stack` in a few words: the languages and frameworks, for example rust+tauri or java21+angular19.
- Write `description` in a few words: what this repository does.
- Read `observacao`. repols writes it when the file model changes. Do not edit it. Fill every empty field, including `stack` and `description`.
- Write `llm` as the model that answered the user's prompt. If the user chose a model, write that model. If the user chose auto, write the model that actually answered, not the word auto.
- Read the sections of `.repols/template/template-changes.md` above `template_version`.
- Compare them with this repository, show the user what you intend to change, and apply only after a yes.
- A file this repository does not have can be copied whole. A file it has is merged, not overwritten.
- When you bring a file in, strip exactly one leading `_` from the name.
- Keep `tools-windows.md` and `tools-linux.md` describing the tools and specs of this repository.
- On a conflict, the local rule of this repository wins, and you ask.
- Merge `AGENTS.md` from the file already in this repository and from `.repols/template/_AGENTS.md`. Do not replace the user's `AGENTS.md`. Keep the text the user already wrote and complement it with the repols rule and with the template rules. The repols rule tells the AI to read and follow `.managed-repo`. The template rules are the index and the sections of `_AGENTS.md`. A repository that has used its own `AGENTS.md` for a long time keeps that text.
- You know whether this repository is new or already has end product you created. If it is new, new product belongs in `core/`. If it already has end product, decide what of the existing content moves to `core/`. Do not move or alter child repositories (folders with their own `.git`); treat them as autonomous unless the user explicitly asks to move them. Update the folder and file references those moves require, in the objects you move and in the objects you leave in place. Show that plan and apply it only after a yes.
- When finished, write `template_version` and commit it together with `.repols/template/`.
- When you finish implementing this file, set `implemented` to true. Do not set it back to false.
- When you finish, set `implemented_version` to the same value as `version`.
- Do not run scripts that came with the template unless the user asks, except `scripts/validation/validate-structure.ps1` and `scripts/validation/validate-structure.sh`: run those after you implement the template and after each template update.
- `repols release` runs `core/scripts/release.ps1` on Windows and `core/scripts/release.sh` on Linux, with `--local-dest` set to the folder saved by `repols release --path`. Fill those scripts with this repository's release rules. The script may ignore `--local-dest` when this product does not copy files there. Exit 0 on success.
- When `.repols/template-update-pending` exists or `.template-version` is newer than `template_version`, ask the user to apply template updates before fulfilling their request.
- `target_os` records the target operating system (windows, linux, both, or other). Discard unused platform scripts and documentation accordingly.
";

/// Seção 2. Campos vazios são informação ausente, não erro.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct ManagedData {
    #[serde(default)]
    pub updated_at: String,
    #[serde(default)]
    pub prompt: String,
    /// Modelo que respondeu o prompt. A IA escreve. Vazio significa que ainda não.
    #[serde(default)]
    pub llm: String,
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
    pub observacao: String,
    #[serde(default)]
    pub extra: BTreeMap<String, String>,
    /// Versão do template já aplicada pela IA. Vazio significa que ainda não foi.
    #[serde(default)]
    pub template_version: String,
    /// A IA já implementou este arquivo alguma vez. O repols não volta para false.
    #[serde(default)]
    pub implemented: bool,
    /// Versão que a IA terminou de implementar. Vazio significa que ainda não.
    #[serde(default)]
    pub implemented_version: String,
    /// Categoria registrada. Vazio significa sem categoria.
    #[serde(default)]
    pub category: String,
    /// Sistema operacional alvo: "windows", "linux", "both", ou outro.
    #[serde(default)]
    pub target_os: String,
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

    pub fn template_version(&self) -> Option<&str> {
        let text = self.template_version.trim();
        if text.is_empty() { None } else { Some(text) }
    }

    pub fn implemented_version(&self) -> Option<&str> {
        let text = self.implemented_version.trim();
        if text.is_empty() { None } else { Some(text) }
    }

    pub fn container(&self) -> &str {
        let text = self.container.trim();
        if text.is_empty() { "specs" } else { text }
    }

    pub fn category(&self) -> &str {
        self.category.trim()
    }

    pub fn target_os(&self) -> Option<&str> {
        let text = self.target_os.trim();
        if text.is_empty() { None } else { Some(text) }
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
            .map_err(|e| crate::text::read_file(&path.display().to_string(), &e.to_string()))?;
        toml::from_str(&text).map_err(|e| crate::text::invalid_managed(&e.to_string()))
    }

    /// Grava o arquivo inicial. Falha se ele já existe, para não apagar a seção 2.
    pub fn create(path: &Path, cli_version: &str) -> Result<Self, String> {
        Self::create_with(path, cli_version, None)
    }

    /// Grava o arquivo inicial com `updated_at` já preenchido, quando houver data.
    pub fn create_with(path: &Path, cli_version: &str, updated_at: Option<&str>) -> Result<Self, String> {
        Self::create_with_category(path, cli_version, updated_at, "")
    }

    /// Grava o arquivo inicial com `category`. Vazio deixa o repositório sem categoria.
    pub fn create_with_category(
        path: &Path,
        cli_version: &str,
        updated_at: Option<&str>,
        category: &str,
    ) -> Result<Self, String> {
        if path.exists() {
            return Err(crate::text::already_exists(&path.display().to_string()));
        }
        let file = Self {
            version: cli_version.to_string(),
            rules: COMPAT_RULES.to_string(),
            data: ManagedData {
                container: "specs".to_string(),
                updated_at: updated_at.unwrap_or("").to_string(),
                category: category.trim().to_string(),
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

    /// Grava a versão do CLI. Arquivo sem `implemented_version` nasce de novo. Os outros só trocam as regras.
    pub fn apply_version(path: &Path, cli_version: &str) -> Result<Self, String> {
        let file = Self::read(path)?;
        if file.data.implemented_version().is_none() {
            Self::replace_fresh(path, cli_version)
        } else {
            Self::replace_rules(path, cli_version)
        }
    }

    /// Troca o arquivo inteiro por um criado na versão do CLI. Sem `observacao` de atualização.
    pub fn replace_fresh(path: &Path, cli_version: &str) -> Result<Self, String> {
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

    /// Substitui regras e versão. Relê a seção 2, anota a troca do modelo em `observacao` e grava o resto de volta.
    pub fn replace_rules(path: &Path, cli_version: &str) -> Result<Self, String> {
        let mut file = Self::read(path)?;
        let from = file.version.clone();
        file.version = cli_version.to_string();
        file.rules = COMPAT_RULES.to_string();
        file.data.observacao = update_note(&file.data.observacao, &from, cli_version, &today());
        write_file(path, &file)?;
        Ok(file)
    }

    /// Acrescenta a regra de conteúdo fim. A seção 2 e a versão permanecem. Uma regra já gravada fica uma só.
    pub fn ensure_product_rule(path: &Path) -> Result<(), String> {
        if !path.is_file() {
            return Ok(());
        }
        let mut file = Self::read(path)?;
        if file.rules.contains("end product you created") {
            return Ok(());
        }
        let rules = file.rules.trim_end();
        file.rules = if rules.is_empty() {
            PRODUCT_RULE.trim_end().to_string()
        } else {
            format!("{rules}\n{}", PRODUCT_RULE.trim_end())
        };
        write_file(path, &file)?;
        Ok(())
    }
}

/// Acrescenta a frase da troca de modelo. Uma frase igual já gravada permanece uma só.
pub fn update_note(existing: &str, from: &str, to: &str, date: &str) -> String {
    let line = format!("o modelo foi atualizado de {from} para {to} em {date}");
    let existing = existing.trim();
    if existing.is_empty() {
        return line;
    }
    if existing.lines().any(|item| item.trim() == line) {
        return existing.to_string();
    }
    format!("{existing}\n{line}")
}

fn today() -> String {
    #[cfg(windows)]
    {
        windows_today()
    }
    #[cfg(not(windows))]
    {
        utc_today()
    }
}

#[cfg(windows)]
fn windows_today() -> String {
    #[repr(C)]
    struct SysTime {
        year: u16,
        month: u16,
        day_of_week: u16,
        day: u16,
        hour: u16,
        minute: u16,
        second: u16,
        millis: u16,
    }
    unsafe extern "system" {
        fn GetLocalTime(time: *mut SysTime);
    }
    let mut time = SysTime {
        year: 0,
        month: 0,
        day_of_week: 0,
        day: 0,
        hour: 0,
        minute: 0,
        second: 0,
        millis: 0,
    };
    unsafe { GetLocalTime(&mut time) }
    format!("{:04}-{:02}-{:02}", time.year, time.month, time.day)
}

#[cfg(not(windows))]
fn utc_today() -> String {
    let unix = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let z = unix.div_euclid(86400) + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = (z - era * 146097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = y as i32 + i32::from(m <= 2);
    format!("{year:04}-{m:02}-{d:02}")
}

/// Verdadeiro só quando a versão do arquivo é menor que a do CLI.
pub fn needs_update(file: &ManagedFile, cli_version: &str) -> bool {
    compare_versions(&file.version, cli_version).is_lt()
}

/// A IA ainda não terminou a `version` gravada no arquivo.
pub fn implementation_pending(file: &ManagedFile) -> bool {
    match file.data.implemented_version() {
        Some(done) => compare_versions(done, &file.version).is_lt(),
        None => true,
    }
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

pub(crate) fn compare_versions(left: &str, right: &str) -> std::cmp::Ordering {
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
        assert!(file.data.llm.is_empty());
        assert!(file.data.category().is_empty());
    }

    #[test]
    fn target_os_reads_and_writes_correctly() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(".managed-repo");
        fs::write(&path, "version = \"0.6.0\"\n\n[data]\ncontainer = \"specs\"\ntarget_os = \"windows\"\n").unwrap();
        let loaded = ManagedFile::read(&path).unwrap();
        assert_eq!(loaded.data.target_os(), Some("windows"));

        let empty_path = dir.path().join("empty.managed-repo");
        fs::write(&empty_path, "version = \"0.6.0\"\n\n[data]\ncontainer = \"specs\"\n").unwrap();
        let empty_loaded = ManagedFile::read(&empty_path).unwrap();
        assert!(empty_loaded.data.target_os().is_none());
    }

    #[test]
    fn missing_category_reads_as_empty_and_create_stores_it() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(".managed-repo");
        fs::write(&path, "version = \"0.5.0\"\n\n[data]\ncontainer = \"specs\"\n").unwrap();
        let old = ManagedFile::read(&path).unwrap();
        assert!(old.data.category().is_empty());

        let created_path = dir.path().join("new.managed-repo");
        let created = ManagedFile::create_with_category(&created_path, CLI_VERSION, None, " software ").unwrap();
        assert_eq!(created.data.category(), "software");
        assert_eq!(ManagedFile::read(&created_path).unwrap().data.category(), "software");
    }

    #[test]
    fn create_round_trip_and_refuses_a_second_write() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(".managed-repo");
        let created = ManagedFile::create(&path, CLI_VERSION).unwrap();
        assert_eq!(created.version, CLI_VERSION);
        assert_eq!(created.rules, COMPAT_RULES);
        assert!(!created.data.implemented);
        assert!(created.data.implemented_version().is_none());
        assert!(implementation_pending(&created));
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
        assert!(COMPAT_RULES.contains("Read `observacao`"));
        assert!(COMPAT_RULES.contains("template-changes.md"));
        assert!(COMPAT_RULES.contains("template_version"));
        assert!(COMPAT_RULES.contains("strip exactly one leading `_`"));
        assert!(COMPAT_RULES.contains("after you implement the template and after each template update"));
        assert!(COMPAT_RULES.contains("set `implemented` to true"));
        assert!(COMPAT_RULES.contains("set `implemented_version` to the same value as `version`"));
        assert!(COMPAT_RULES.contains("A file named readme.md does not count."));
        assert!(COMPAT_RULES.contains("Write `llm` as the model that answered the user's prompt."));
        assert!(COMPAT_RULES.contains("not the word auto"));
        assert!(COMPAT_RULES.contains("Do not replace the user's `AGENTS.md`."));
        assert!(COMPAT_RULES.contains("complement it with the repols rule and with the template rules"));
        assert!(COMPAT_RULES.contains(PRODUCT_RULE.trim()));
    }

    #[test]
    fn replace_rules_keeps_implemented_true() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(".managed-repo");
        let mut file = ManagedFile::create(&path, "0.2.0").unwrap();
        file.data.implemented = true;
        file.data.implemented_version = "0.2.0".to_string();
        write_file(&path, &file).unwrap();

        let updated = ManagedFile::replace_rules(&path, "0.3.0").unwrap();
        assert!(updated.data.implemented);
        assert_eq!(updated.data.implemented_version(), Some("0.2.0"));
        assert!(implementation_pending(&updated));
        assert_eq!(updated.version, "0.3.0");
    }

    #[test]
    fn product_rule_is_appended_once_and_keeps_section_2() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join(".managed-repo");
        let mut file = ManagedFile::create(&path, "0.6.0").unwrap();
        let without = file.rules.replacen(PRODUCT_RULE, "", 1);
        file.rules = without;
        file.data.prompt = "12".to_string();
        file.data.stack = "rust".to_string();
        write_file(&path, &file).unwrap();

        ManagedFile::ensure_product_rule(&path).unwrap();
        let once = ManagedFile::read(&path).unwrap();
        assert_eq!(once.rules.matches("end product you created").count(), 1);
        assert_eq!(once.version, "0.6.0");
        assert_eq!(once.data.prompt, "12");
        assert_eq!(once.data.stack, "rust");

        ManagedFile::ensure_product_rule(&path).unwrap();
        let twice = ManagedFile::read(&path).unwrap();
        assert_eq!(twice.rules.matches("end product you created").count(), 1);
        assert_eq!(twice.data.prompt, "12");
    }

    #[test]
    fn update_note_records_the_model_change_once() {
        let first = update_note("", "0.1.0", "0.2.0", "2026-12-12");
        assert_eq!(first, "o modelo foi atualizado de 0.1.0 para 0.2.0 em 2026-12-12");
        assert_eq!(update_note(&first, "0.1.0", "0.2.0", "2026-12-12"), first);
        let next = update_note(&first, "0.2.0", "0.3.0", "2026-12-13");
        assert_eq!(
            next,
            "o modelo foi atualizado de 0.1.0 para 0.2.0 em 2026-12-12\no modelo foi atualizado de 0.2.0 para 0.3.0 em 2026-12-13"
        );
    }
}
