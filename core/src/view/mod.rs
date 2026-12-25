//! Ficha de um repositório. A pergunta fica no CLI.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::config::plain_path;
use crate::domain::{CLI_VERSION, RepoStatus};
use crate::git::{self, inspect};
use crate::init::local_minute;
use crate::managed::{ManagedData, ManagedFile};
use crate::render::table::{self, Row};
use crate::render::{self, format_when, paint, paint_task, status_color, TaskTone};
use crate::status::derive;
use crate::tasks::count;

#[derive(Clone)]
pub struct Input {
    pub fetch: bool,
    pub wrap: bool,
    pub max_col_width: Option<usize>,
    pub color: bool,
    pub width: usize,
    /// Versão do template em uso. Vazio significa que o repols não achou o template.
    pub template_in_use: Option<String>,
    /// Nota do usuário, gravada no `repols.json`.
    pub user_notes: String,
    /// Linha de backup da ficha.
    pub backup: String,
}

pub fn stored_prompt(path: &Path) -> String {
    let text = ManagedFile::read(&path.join(".managed-repo"))
        .map(|file| file.data.prompt.trim().to_string())
        .unwrap_or_default();
    if text.is_empty() {
        crate::text::none().to_string()
    } else {
        text
    }
}

pub fn resolve(target: &str, repos: &[PathBuf]) -> Result<PathBuf, String> {
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    resolve_in(target, repos, &cwd)
}

/// Resolve o alvo. `.` e `..` viram a pasta atual ou a pasta acima.
pub fn resolve_in(target: &str, repos: &[PathBuf], cwd: &Path) -> Result<PathBuf, String> {
    if let Some(folder) = expand_dot(target, cwd) {
        if let Some(repo) = repo_from_folder(&folder, repos) {
            return Ok(repo);
        }
        return Err(crate::text::no_match(target));
    }
    resolve_name(target, repos)
}

/// Repo registrado da pasta, ou da raiz registrada mais próxima acima dela.
pub fn repo_from_folder(folder: &Path, repos: &[PathBuf]) -> Option<PathBuf> {
    let mut dir = plain_path(folder.canonicalize().unwrap_or_else(|_| folder.to_path_buf()));
    loop {
        if let Some(found) = repos.iter().find(|repo| crate::config::same_path(repo, &dir)) {
            return Some(found.clone());
        }
        if !dir.pop() {
            return None;
        }
    }
}

/// Sem alvo, o repo da pasta atual. Fora de um repo registrado, `None`.
pub fn cwd_repo(repos: &[PathBuf]) -> Option<PathBuf> {
    let cwd = std::env::current_dir().ok()?;
    repo_from_folder(&cwd, repos)
}

fn expand_dot(target: &str, cwd: &Path) -> Option<PathBuf> {
    match target.trim() {
        "." => Some(cwd.to_path_buf()),
        ".." => cwd.parent().map(Path::to_path_buf).or_else(|| Some(cwd.to_path_buf())),
        _ => None,
    }
}

fn resolve_name(target: &str, repos: &[PathBuf]) -> Result<PathBuf, String> {
    let wanted = target_key(target);
    if wanted.is_empty() {
        return Err(crate::text::no_match_empty());
    }
    let hits: Vec<&PathBuf> = repos.iter().filter(|repo| matches_target(repo, &wanted)).collect();
    if hits.is_empty() {
        return Err(crate::text::no_match(target));
    }
    if hits.len() == 1 {
        return Ok(hits[0].clone());
    }
    let exact: Vec<&&PathBuf> = hits.iter().filter(|repo| path_key(repo) == wanted).collect();
    if exact.len() == 1 {
        return Ok((*exact[0]).clone());
    }
    let mut lines = vec![crate::text::many_matches(target)];
    for hit in &hits {
        lines.push(format!("  {}", plain_path((*hit).clone()).display()));
    }
    Err(lines.join("\n"))
}

pub fn render(path: &Path, input: &Input) -> String {
    let exists = path.is_dir() && path.join(".managed-repo").is_file();
    let plain = plain_path(if exists {
        path.canonicalize().unwrap_or_else(|_| path.to_path_buf())
    } else {
        path.to_path_buf()
    });
    let name = plain
        .file_name()
        .map(|part| part.to_string_lossy().into_owned())
        .unwrap_or_default();
    let file = if exists {
        ManagedFile::read(&plain.join(".managed-repo")).ok()
    } else {
        None
    };
    let data = file.as_ref().map(|file| file.data.clone()).unwrap_or_default();
    let snapshot = inspect(&plain, exists && input.fetch);
    let card = git::card(&plain);
    let tasks = if exists {
        count(&plain, &data)
    } else {
        crate::domain::TaskCounts::default()
    };
    let (status, updated_at) = if exists {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);
        derive(
            data.own_updated_at(),
            snapshot.last_commit.as_deref(),
            tasks,
            data.custom_status(),
            now,
        )
    } else {
        (RepoStatus::NotFound, None)
    };
    let rows = rows(
        &plain,
        &name,
        exists,
        file.as_ref(),
        &data,
        &status,
        updated_at.as_deref(),
        snapshot.last_commit.as_deref(),
        &snapshot.info,
        &card,
        &tasks,
        &template_value(&plain, input.template_in_use.as_deref(), input.color),
        input.user_notes.trim(),
        input.backup.trim(),
        input.color,
    );
    let options = table::Options {
        wrap: input.wrap,
        max_col_width: input.max_col_width,
        width: input.width,
    };
    let key_width = rows.iter().map(|row| table::visible(&row.key)).max().unwrap_or(0);
    let prompt_limit = table::prompt_column_limit(&options, key_width);
    let rows: Vec<table::Row> = rows
        .into_iter()
        .map(|row| {
            if row.key == "prompt" {
                table::Row {
                    value: table::clip_end(&row.value, prompt_limit),
                    ..row
                }
            } else {
                row
            }
        })
        .collect();
    let table = table::render(&rows, &options);
    let root = root_block(if exists { plain.as_path() } else { path }, input.width);
    format!("{table}\n$$view: linha entre tabela e raiz$$\n{root}\n")
}

fn rows(
    path: &Path,
    name: &str,
    exists: bool,
    file: Option<&ManagedFile>,
    data: &ManagedData,
    status: &RepoStatus,
    updated_at: Option<&str>,
    last_commit: Option<&str>,
    git_info: &crate::domain::GitInfo,
    card: &git::GitCard,
    tasks: &crate::domain::TaskCounts,
    template: &str,
    user_notes: &str,
    backup: &str,
    color: bool,
) -> Vec<Row> {
    let outdated = file.is_some_and(|file| crate::managed::needs_update(file, CLI_VERSION));
    let name_value = if !exists {
        paint(name, render::RED, color)
    } else if outdated {
        paint(name, render::LIGHT_YELLOW, color)
    } else {
        name.to_string()
    };
    let name_key = if !exists {
        paint(crate::text::key_name(), render::RED, color)
    } else {
        crate::text::key_name().to_string()
    };
    vec![
        Row { key: name_key, value: name_value },
        Row { key: crate::text::key_path().to_string(), value: path.display().to_string() },
        Row { key: crate::text::key_description().to_string(), value: data.description.trim().to_string() },
        Row { key: crate::text::key_stack().to_string(), value: data.stack.trim().to_string() },
        Row { key: crate::text::key_updated().to_string(), value: updated_text(data, updated_at, last_commit) },
        Row {
            key: crate::text::key_status().to_string(),
            value: paint(&crate::text::status_label(status), status_color(status), color),
        },
        Row { key: crate::text::key_tasks().to_string(), value: tasks_text(tasks, color) },
        Row {
            key: crate::text::key_container().to_string(),
            value: if file.is_some() { data.container().to_string() } else { String::new() },
        },
        Row { key: crate::text::key_extra().to_string(), value: extra_text(data) },
        Row { key: crate::text::key_git().to_string(), value: git::describe_git(git_info) },
        Row { key: crate::text::key_branch().to_string(), value: card.branch.clone() },
        Row { key: crate::text::key_commit().to_string(), value: card.commit.clone() },
        Row { key: crate::text::key_remote().to_string(), value: or_none(&card.remote) },
        Row { key: crate::text::key_repols_ver().to_string(), value: version_text(file, color) },
        Row { key: crate::text::key_template().to_string(), value: template.to_string() },
        Row { key: crate::text::key_agent_note().to_string(), value: data.observacao.trim().to_string() },
        Row { key: crate::text::key_user_notes().to_string(), value: user_notes.to_string() },
        Row { key: crate::text::key_backup().to_string(), value: backup.to_string() },
        Row { key: crate::text::key_prompt().to_string(), value: data.prompt.trim().to_string() },
        Row { key: crate::text::key_llm().to_string(), value: data.llm.trim().to_string() },
        Row { key: crate::text::key_started().to_string(), value: data.started_at.trim().to_string() },
        Row { key: crate::text::key_finished().to_string(), value: data.finished_at.trim().to_string() },
        Row { key: crate::text::key_duration().to_string(), value: data.duration.trim().to_string() },
    ]
}

fn template_value(path: &Path, in_use: Option<&str>, color: bool) -> String {
    let Some(version) = in_use else {
        return crate::text::template_not_found().to_string();
    };
    let state = crate::template::detect(path, version);
    if let crate::template::State::Delivered { repo, delivered } = &state {
        if repo.is_empty() {
            let note = crate::text::not_implemented();
            return format!("{delivered} {}", paint(note, render::LIGHT_YELLOW, color));
        }
    }
    let (text, yellow) = crate::template::status_text(&state);
    if yellow {
        paint(&text, render::LIGHT_YELLOW, color)
    } else {
        text
    }
}

fn updated_text(data: &ManagedData, updated_at: Option<&str>, last_commit: Option<&str>) -> String {
    if data.own_updated_at().is_some() {
        let Some(shown) = updated_at else {
            return String::new();
        };
        return crate::text::from_updated_at(&minute(shown));
    }
    if last_commit.is_some() {
        let Some(shown) = updated_at else {
            return String::new();
        };
        return crate::text::from_last_commit(&minute(shown));
    }
    minute_or_empty(updated_at)
}

fn minute(raw: &str) -> String {
    let shown = format_when(Some(raw));
    let trimmed = shown.trim();
    if trimmed.is_empty() { raw.trim().to_string() } else { trimmed.to_string() }
}

fn minute_or_empty(raw: Option<&str>) -> String {
    raw.map(minute).unwrap_or_default()
}

fn version_text(file: Option<&ManagedFile>, color: bool) -> String {
    let Some(file) = file else {
        return String::new();
    };
    if crate::managed::needs_update(file, CLI_VERSION) {
        let note = crate::text::needs_update_to(CLI_VERSION);
        return format!("{} {}", file.version, paint(&note, render::LIGHT_YELLOW, color));
    }
    if crate::managed::implementation_pending(file) {
        let note = match file.data.implemented_version() {
            Some(done) => crate::text::implemented_note(done),
            None => crate::text::not_implemented().to_string(),
        };
        return format!("{} {}", file.version, paint(&note, render::LIGHT_YELLOW, color));
    }
    file.version.clone()
}

fn or_none(value: &str) -> String {
    let value = value.trim();
    if value.is_empty() {
        crate::text::none().to_string()
    } else {
        value.to_string()
    }
}

fn tasks_text(tasks: &crate::domain::TaskCounts, color: bool) -> String {
    let mut parts = Vec::new();
    if tasks.todo > 0 {
        parts.push(paint_task(&crate::text::task_brief(tasks.todo, crate::text::TaskWord::Todo), TaskTone::Todo, color));
    }
    if tasks.doing > 0 {
        parts.push(paint_task(&crate::text::task_brief(tasks.doing, crate::text::TaskWord::Doing), TaskTone::Doing, color));
    }
    if tasks.done > 0 {
        parts.push(paint_task(&crate::text::task_brief(tasks.done, crate::text::TaskWord::Done), TaskTone::Done, color));
    }
    if parts.is_empty() {
        return crate::text::none().to_string();
    }
    parts.join(", ")
}

fn extra_text(data: &ManagedData) -> String {
    data.extra
        .iter()
        .map(|(folder, state)| format!("{folder}={state}"))
        .collect::<Vec<_>>()
        .join(", ")
}

pub fn root_block(path: &Path, width: usize) -> String {
    let (folders, files) = root_entries(path);
    let title = crate::text::root_title(folders.len(), files.len());
    let body = if folders.is_empty() && files.is_empty() {
        String::new()
    } else if folders.is_empty() {
        column(crate::text::files_header(), &files).join("\n")
    } else if files.is_empty() {
        column(crate::text::folders_header(), &folders).join("\n")
    } else if width < 70 {
        let (first, second) = ordered_columns(&folders, &files);
        format!("{}\n$$view: linha entre colunas da raiz$$\n{}", first.join("\n"), second.join("\n"))
    } else {
        let (left, right) = ordered_columns(&folders, &files);
        side_by_side(&left, &right)
    };
    if body.is_empty() {
        title
    } else {
        format!("{title}\n$$view: linha depois do titulo da raiz$$\n{body}")
    }
}

struct Item {
    label: String,
    when: String,
}

fn root_entries(path: &Path) -> (Vec<Item>, Vec<Item>) {
    let mut folders = Vec::new();
    let mut files = Vec::new();
    let Ok(read) = fs::read_dir(path) else {
        return (folders, files);
    };
    for entry in read.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name == ".git" {
            continue;
        }
        let is_dir = entry.file_type().map(|kind| kind.is_dir()).unwrap_or(false);
        let when = entry
            .metadata()
            .and_then(|meta| meta.modified())
            .map(local_minute)
            .unwrap_or_default();
        let item = Item {
            label: if is_dir { format!("{name}/") } else { name },
            when,
        };
        if is_dir {
            folders.push(item);
        } else {
            files.push(item);
        }
    }
    let by_name = |left: &Item, right: &Item| {
        left.label.to_ascii_lowercase().cmp(&right.label.to_ascii_lowercase())
    };
    folders.sort_by(by_name);
    files.sort_by(by_name);
    (folders, files)
}

/// O grupo maior fica na primeira coluna. Empate deixa as pastas primeiro.
fn ordered_columns(folders: &[Item], files: &[Item]) -> (Vec<String>, Vec<String>) {
    if files.len() > folders.len() {
        (column(crate::text::files_header(), files), column(crate::text::folders_header(), folders))
    } else {
        (column(crate::text::folders_header(), folders), column(crate::text::files_header(), files))
    }
}

fn column(title: &str, items: &[Item]) -> Vec<String> {
    let name_width = items.iter().map(|item| table::visible(&item.label)).max().unwrap_or(0);
    let mut lines = vec![title.to_string()];
    for item in items {
        let label = pad_plain(&item.label, name_width);
        lines.push(format!("{label}  {}", item.when));
    }
    let width = lines.iter().map(|line| table::visible(line)).max().unwrap_or(0);
    lines.into_iter().map(|line| pad_plain(&line, width)).collect()
}

fn side_by_side(left: &[String], right: &[String]) -> String {
    let rows = left.len().max(right.len());
    let mut out = String::new();
    for index in 0..rows {
        if index > 0 {
            out.push('\n');
        }
        let left = left.get(index).map(String::as_str).unwrap_or("");
        let right = right.get(index).map(|line| line.trim_end()).unwrap_or("");
        out.push_str(left);
        out.push_str("  ");
        out.push_str(right);
    }
    out
}

fn pad_plain(text: &str, width: usize) -> String {
    let gap = width.saturating_sub(table::visible(text));
    format!("{text}{}", " ".repeat(gap))
}

fn target_key(target: &str) -> String {
    fold(target.trim().trim_end_matches(['\\', '/']))
}

fn path_key(path: &Path) -> String {
    fold(&plain_path(path.to_path_buf()).to_string_lossy())
}

fn fold(text: &str) -> String {
    let unified = text.replace('/', "\\");
    if cfg!(windows) {
        unified.to_ascii_lowercase()
    } else {
        unified
    }
}

fn matches_target(repo: &Path, wanted: &str) -> bool {
    let repo_key = path_key(repo);
    let name = repo_key.rsplit('\\').next().unwrap_or(&repo_key);
    name == wanted || repo_key == wanted || repo_key.ends_with(&format!("\\{wanted}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn resolve_by_name_path_and_ambiguity() {
        let repos = vec![
            PathBuf::from(r"D:\proj\one"),
            PathBuf::from(r"D:\proj\tool\repols"),
            PathBuf::from(r"D:\other\repols"),
        ];
        assert_eq!(resolve("one", &repos).unwrap(), repos[0]);
        assert_eq!(resolve(r"tool\repols", &repos).unwrap(), repos[1]);
        assert_eq!(resolve(r"D:\other\repols", &repos).unwrap(), repos[2]);
        let ambiguous = resolve("repols", &repos).unwrap_err();
        assert!(ambiguous.contains("More than one"));
        assert!(ambiguous.contains(r"D:\proj\tool\repols"));
        assert!(ambiguous.contains(r"D:\other\repols"));
        let missing = resolve("gone", &repos).unwrap_err();
        assert!(missing.contains("No managed repository"));
    }

    #[test]
    fn dot_and_parent_resolve_the_registered_root() {
        let root = tempfile::tempdir().unwrap();
        let repo = root.path().join("proj");
        let nested = repo.join("docs");
        let other = root.path().join("other");
        fs::create_dir_all(&nested).unwrap();
        fs::create_dir(&other).unwrap();
        let repos = vec![repo.clone(), other.clone()];
        assert_eq!(resolve_in(".", &repos, &repo).unwrap(), repo);
        assert_eq!(resolve_in(".", &repos, &nested).unwrap(), repo);
        assert_eq!(resolve_in("..", &repos, &nested).unwrap(), repo);
        assert!(resolve_in(".", &repos, root.path()).is_err());
        assert_eq!(repo_from_folder(&repo, &repos).unwrap(), repo);
        assert_eq!(repo_from_folder(&nested, &repos).unwrap(), repo);
        assert!(repo_from_folder(root.path(), &repos).is_none());
        assert_eq!(resolve_in("other", &repos, &nested).unwrap(), other);
        let child = repo.join("child");
        fs::create_dir(&child).unwrap();
        let nested_repos = vec![repo.clone(), child.clone()];
        assert_eq!(repo_from_folder(&child, &nested_repos).unwrap(), child);
        assert_eq!(resolve_in(".", &nested_repos, &child).unwrap(), child);
    }

    #[test]
    fn updated_line_names_the_source() {
        let mut data = ManagedData::default();
        data.updated_at = "2026-12-13T14:18:00Z".to_string();
        let own = updated_text(&data, Some("2026-12-13T14:18:00Z"), Some("2026-12-12T10:00:00Z"));
        assert_eq!(own, "2026-12-13 14:18 (from updated_at)");
        data.updated_at.clear();
        let commit = updated_text(&data, Some("2026-12-12T10:00:00Z"), Some("2026-12-12T10:00:00Z"));
        assert_eq!(commit, "2026-12-12 10:00 (from last commit)");
    }

    #[test]
    fn root_uses_two_columns_and_hides_git() {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir(dir.path().join("docs")).unwrap();
        fs::create_dir(dir.path().join(".git")).unwrap();
        fs::write(dir.path().join("readme.md"), "a").unwrap();
        let wide = root_block(dir.path(), 100);
        assert!(wide.starts_with("ROOT (1 folders, 1 files)"));
        assert!(wide.contains("docs/"));
        assert!(wide.contains("readme.md"));
        assert!(!wide.contains(".git"));
        let same = wide.lines().find(|line| line.contains("docs/") && line.contains("readme.md"));
        assert!(same.is_some(), "{wide}");
        let narrow = root_block(dir.path(), 40);
        assert!(narrow.lines().all(|line| !(line.contains("docs/") && line.contains("readme.md"))));
        assert!(narrow.contains("FOLDERS"));
        assert!(narrow.contains("FILES"));
        let header = wide.lines().find(|line| line.contains("FOLDERS") && line.contains("FILES")).unwrap();
        assert!(header.find("FOLDERS") < header.find("FILES"));
    }

    #[test]
    fn an_empty_task_count_says_none() {
        assert_eq!(tasks_text(&crate::domain::TaskCounts::default(), false), "none");
        let some = crate::domain::TaskCounts { todo: 1, doing: 0, done: 0 };
        assert_eq!(tasks_text(&some, false), "1 to-do");
    }

    #[test]
    fn the_larger_root_kind_takes_the_first_column() {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir(dir.path().join("docs")).unwrap();
        fs::write(dir.path().join("a.txt"), "a").unwrap();
        fs::write(dir.path().join("b.txt"), "b").unwrap();
        fs::write(dir.path().join("c.txt"), "c").unwrap();
        let text = root_block(dir.path(), 100);
        let header = text.lines().find(|line| line.contains("FILES") && line.contains("FOLDERS")).unwrap();
        assert!(header.find("FILES") < header.find("FOLDERS"));
        assert!(text.lines().any(|line| line.starts_with("c.txt")));
    }

    #[test]
    fn files_take_the_first_column_when_there_is_no_folder() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("b.txt"), "b").unwrap();
        fs::write(dir.path().join("a.txt"), "a").unwrap();
        let text = root_block(dir.path(), 100);
        assert!(text.starts_with("ROOT (0 folders, 2 files)"));
        assert!(!text.contains("FOLDERS"));
        let files: Vec<_> = text.lines().filter(|line| line.contains(".txt")).collect();
        assert!(files[0].contains("a.txt"));
        assert!(files[1].contains("b.txt"));
    }

    #[test]
    fn a_missing_repo_names_the_version_gap_only_when_the_file_is_old() {
        let dir = tempfile::tempdir().unwrap();
        let old = ManagedFile {
            version: "0.1.0".to_string(),
            rules: String::new(),
            data: ManagedData {
                description: "view".to_string(),
                ..ManagedData::default()
            },
        };
        fs::write(dir.path().join(".managed-repo"), toml::to_string_pretty(&old).unwrap()).unwrap();
        let text = render(
            dir.path(),
            &Input {
                fetch: false,
                wrap: false,
                max_col_width: None,
                color: true,
                width: 100,
                template_in_use: None,
                user_notes: String::new(),
                backup: String::new(),
            },
        );
        assert!(text.contains("template not found"));
        assert!(text.contains("repols ver"));
        assert!(text.contains("0.1.0"));
        assert!(text.contains(&format!("needs update to {CLI_VERSION}")));
        assert!(!text.contains("not implemented"));
        assert!(text.contains("\u{1b}[93m"));
        assert!(text.contains("view"));
        assert!(text.contains("│ name"));
    }

    #[test]
    fn a_current_file_shows_the_implementation_gap() {
        let dir = tempfile::tempdir().unwrap();
        let current = ManagedFile {
            version: CLI_VERSION.to_string(),
            rules: String::new(),
            data: ManagedData::default(),
        };
        fs::write(dir.path().join(".managed-repo"), toml::to_string_pretty(&current).unwrap()).unwrap();
        let input = Input {
            fetch: false,
            wrap: false,
            max_col_width: None,
            color: false,
            width: 100,
            template_in_use: None,
            user_notes: "lembrar o backup".to_string(),
            backup: "none".to_string(),
        };
        let text = render(dir.path(), &input);
        assert!(text.ends_with('\n'));
        assert!(!text.ends_with("\n\n"));

        let long = "Read AGENTS.md and .managed-repo. ".repeat(30);
        let wide = ManagedFile {
            version: CLI_VERSION.to_string(),
            rules: String::new(),
            data: ManagedData {
                prompt: long.clone(),
                ..ManagedData::default()
            },
        };
        fs::write(dir.path().join(".managed-repo"), toml::to_string_pretty(&wide).unwrap()).unwrap();
        let narrow = Input { width: 80, ..input.clone() };
        let text = render(dir.path(), &narrow);
        let card = text.split("ROOT").next().unwrap();
        assert!(card.contains("..."));
        assert!(!card.contains(long.trim()));
        assert!(card.lines().all(|line| crate::render::table::visible(line) <= 80));
        assert!(text.contains(&format!("{CLI_VERSION} (not implemented)")));
        assert!(text.contains("│ agent-note"));
        assert!(text.contains("│ user-notes"));
        assert!(text.contains("lembrar o backup"));
        assert!(!text.contains("│ notes"));
        assert!(!text.contains("observacao"));
        assert!(text.lines().any(|line| line.contains("│ remote") && line.contains("none")));

        let behind = ManagedFile {
            version: CLI_VERSION.to_string(),
            rules: String::new(),
            data: ManagedData {
                implemented: true,
                implemented_version: "0.1.0".to_string(),
                ..ManagedData::default()
            },
        };
        fs::write(dir.path().join(".managed-repo"), toml::to_string_pretty(&behind).unwrap()).unwrap();
        let text = render(dir.path(), &input);
        assert!(text.contains(&format!("{CLI_VERSION} (implemented 0.1.0)")));

        let done = ManagedFile {
            version: CLI_VERSION.to_string(),
            rules: String::new(),
            data: ManagedData {
                implemented: true,
                implemented_version: CLI_VERSION.to_string(),
                llm: "grok-4.7".to_string(),
                ..ManagedData::default()
            },
        };
        fs::write(dir.path().join(".managed-repo"), toml::to_string_pretty(&done).unwrap()).unwrap();
        let text = render(dir.path(), &input);
        assert!(text.contains(CLI_VERSION));
        assert!(!text.contains("not implemented"));
        assert!(!text.contains("(implemented"));
        assert!(text.lines().any(|line| line.contains("│ llm") && line.contains("grok-4.7")));
    }

    #[test]
    fn the_template_note_is_yellow_and_the_version_is_not() {
        let dir = tempfile::tempdir().unwrap();
        let template = dir.path().join(".repols").join("template");
        fs::create_dir_all(&template).unwrap();
        fs::write(template.join(".template-version"), "1.0.0\n").unwrap();
        let text = template_value(dir.path(), Some("1.0.0"), true);
        assert!(text.starts_with("1.0.0 "));
        assert!(text.contains("\u{1b}[93m(not implemented)"));
        assert!(!text.starts_with('\u{1b}'));
    }
}
