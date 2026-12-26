//! Render da lista. A largura entra como parâmetro para o teste não depender do terminal.

use std::cmp::Ordering;
use std::io::{self, IsTerminal, Write};
use std::path::{Component, Path, PathBuf, Prefix};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering as AtomicOrdering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use unicode_width::UnicodeWidthStr;

use crate::domain::{GitHost, GitInfo, ManagedRepo, RepoStatus, TaskCounts};

pub mod table;

static OPENING_PRINTED: AtomicBool = AtomicBool::new(false);
static BODY_STARTED: AtomicBool = AtomicBool::new(false);

pub(crate) const RESET: &str = "\u{1b}[0m";
const BRIGHT_WHITE: &str = "\u{1b}[97m";
const DARK_GRAY: &str = "\u{1b}[90m";
const LIGHT_BLUE: &str = "\u{1b}[94m";
pub(crate) const LIGHT_YELLOW: &str = "\u{1b}[93m";
pub(crate) const RED: &str = "\u{1b}[31m";
const GRAY: &str = "\u{1b}[37m";
const BLACK: &str = "\u{1b}[30m";
const BG_YELLOW: &str = "\u{1b}[43m";
const BG_BLUE: &str = "\u{1b}[44m";
const BG_GREEN: &str = "\u{1b}[42m";

#[derive(Debug, Clone, Copy)]
pub struct Layout {
    pub width: usize,
    pub color: bool,
    pub show_drive: bool,
}

pub fn render(repos: &[ManagedRepo], layout: Layout) -> String {
    render_marked(repos, layout, &[])
}

/// Verdadeiro quando o primeiro campo de `--sort` é `category`.
pub fn sorts_by_category(spec: &str) -> bool {
    spec.split(',')
        .map(str::trim)
        .find(|field| !field.is_empty())
        == Some("category")
}

/// Igual a `render`, e o nome de quem está em `updates` sai amarelo.
pub fn render_marked(repos: &[ManagedRepo], layout: Layout, updates: &[PathBuf]) -> String {
    render_rows(repos, layout, updates, false)
}

/// Lista com cabeçalho de grupo. Sem categoria fica no último grupo.
pub fn render_grouped(repos: &[ManagedRepo], layout: Layout, updates: &[PathBuf]) -> String {
    render_rows(repos, layout, updates, true)
}

fn render_rows(repos: &[ManagedRepo], layout: Layout, updates: &[PathBuf], grouped: bool) -> String {
    if repos.is_empty() {
        return String::new();
    }
    let mut out = String::new();
    let name_width = repos.iter().map(|repo| width(&repo.name)).max().unwrap_or(0);
    let status_width = repos
        .iter()
        .map(|repo| width(&crate::text::status_label(&repo.status)))
        .max()
        .unwrap_or(0);
    let sigil_width = repos
        .iter()
        .map(|repo| width(template_sigil_text(repo)))
        .max()
        .unwrap_or(0);
    let git_width = repos
        .iter()
        .filter(|repo| !matches!(repo.status, RepoStatus::NotFound))
        .map(|repo| width(&git_text(&repo.git)))
        .max()
        .unwrap_or(0);
    let mut current: Option<String> = None;
    for repo in repos {
        if grouped {
            let label = group_label(repo);
            if current.as_deref() != Some(label.as_str()) {
                out.push_str(&label);
                out.push('\n');
                current = Some(label);
            }
        }
        let mark = name_needs_update(&repo.path, updates);
        out.push_str(&render_row(
            repo,
            name_width,
            status_width,
            git_width,
            sigil_width,
            layout,
            mark,
        ));
        out.push('\n');
    }
    out.push_str(crate::text::git_legend());
    out.push('\n');
    let template = repos.iter().any(|repo| repo.template.is_some());
    let backup = repos.iter().any(|repo| repo.backup.is_some());
    if template || backup {
        if template {
            out.push_str(crate::text::template_legend());
        }
        if backup {
            if template {
                out.push_str(", ");
            }
            out.push_str(crate::text::backup_legend());
        }
        out.push('\n');
    }
    out
}

pub fn name_needs_update(path: &Path, updates: &[PathBuf]) -> bool {
    updates.iter().any(|item| paths_match(path, item))
}

/// Pinta só o último componente, que é o nome do repo.
pub fn mark_repo_name(path: &Path, color: bool) -> String {
    let text = path.display().to_string();
    if !color {
        return text;
    }
    let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
        return text;
    };
    if name.is_empty() {
        return text;
    }
    let Some(at) = text.rfind(name) else {
        return text;
    };
    format!(
        "{}{LIGHT_YELLOW}{name}{RESET}{}",
        &text[..at],
        &text[at + name.len()..]
    )
}

/// `updated` é o mais recente primeiro. Vários campos se separam por vírgula.
pub fn sort_repos(repos: &mut [ManagedRepo], spec: &str) {
    let fields: Vec<&str> = spec.split(',').map(str::trim).filter(|f| !f.is_empty()).collect();
    let fields = if fields.is_empty() { vec!["updated"] } else { fields };
    repos.sort_by(|a, b| {
        let mut order = Ordering::Equal;
        for field in &fields {
            order = match *field {
                "name" => a.name.cmp(&b.name),
                "status" => a.status.label().cmp(b.status.label()),
                "updated" => cmp_updated(a, b),
                "category" => cmp_category(a, b),
                _ => Ordering::Equal,
            };
            if order != Ordering::Equal {
                break;
            }
        }
        if order == Ordering::Equal && fields.first() == Some(&"category") {
            order = cmp_updated(a, b);
        }
        if order == Ordering::Equal {
            a.name.cmp(&b.name)
        } else {
            order
        }
    });
}

fn cmp_category(a: &ManagedRepo, b: &ManagedRepo) -> Ordering {
    match (a.category.is_empty(), b.category.is_empty()) {
        (true, true) => Ordering::Equal,
        (true, false) => Ordering::Greater,
        (false, true) => Ordering::Less,
        (false, false) => a.category.cmp(&b.category),
    }
}

fn group_label(repo: &ManagedRepo) -> String {
    if repo.category.is_empty() {
        crate::text::no_category().to_string()
    } else {
        repo.category.clone()
    }
}

pub fn terminal_width() -> usize {
    crossterm::terminal::size()
        .map(|(columns, _)| columns as usize)
        .unwrap_or(80)
}

pub fn color_enabled(no_color: bool, is_tty: bool) -> bool {
    let term = std::env::var("TERM").ok();
    accepts_color(no_color, is_tty, term.as_deref())
}

fn accepts_color(no_color: bool, is_tty: bool, term: Option<&str>) -> bool {
    is_tty && !no_color && term != Some("dumb")
}

/// Cabeçalho de toda tela. O título fica sozinho; a linha em branco vem da tela ou da pergunta.
pub fn print_opening(no_color: bool) {
    let color = color_enabled(no_color || std::env::var_os("NO_COLOR").is_some(), io::stdout().is_terminal());
    print!("{}", opening(color));
    let _ = io::stdout().flush();
    OPENING_PRINTED.store(true, AtomicOrdering::SeqCst);
    BODY_STARTED.store(false, AtomicOrdering::SeqCst);
}

pub fn opening_printed() -> bool {
    OPENING_PRINTED.load(AtomicOrdering::SeqCst)
}

pub fn body_started() -> bool {
    BODY_STARTED.load(AtomicOrdering::SeqCst)
}

/// Primeira linha de um bloco de várias linhas, e de cada pergunta.
pub fn leading_blank() {
    println!();
    BODY_STARTED.store(true, AtomicOrdering::SeqCst);
}

/// Abre o corpo depois do título. Só imprime se nenhuma tela ou pergunta ainda começou.
pub fn begin_body() {
    if !BODY_STARTED.swap(true, AtomicOrdering::SeqCst) {
        println!();
    }
}

pub fn paint_info(text: &str, color: bool) -> String {
    paint(text, LIGHT_BLUE, color)
}

pub fn paint_warn(text: &str, color: bool) -> String {
    paint(text, LIGHT_YELLOW, color)
}

pub fn paint_error(text: &str, color: bool) -> String {
    paint(text, RED, color)
}

fn opening(color: bool) -> String {
    format!("{}\n", header(color))
}

const DOT_STEP_MS: u64 = 50;
const DOT_EVERY_MS: u64 = 1000;

/// Um `.` a cada segundo, depois da linha em branco do cabeçalho, até a lista ficar pronta.
pub struct Dots {
    stop: Arc<AtomicBool>,
    printed: Arc<AtomicUsize>,
    handle: Option<thread::JoinHandle<()>>,
}

impl Dots {
    pub fn start() -> Self {
        if !io::stdout().is_terminal() {
            return Self {
                stop: Arc::new(AtomicBool::new(true)),
                printed: Arc::new(AtomicUsize::new(0)),
                handle: None,
            };
        }
        let stop = Arc::new(AtomicBool::new(false));
        let printed = Arc::new(AtomicUsize::new(0));
        let stop_flag = Arc::clone(&stop);
        let printed_flag = Arc::clone(&printed);
        let handle = thread::spawn(move || {
            let mut waited = 0u64;
            while !stop_flag.load(AtomicOrdering::Relaxed) {
                thread::sleep(Duration::from_millis(DOT_STEP_MS));
                if stop_flag.load(AtomicOrdering::Relaxed) {
                    break;
                }
                let (next, due) = next_dot(waited, DOT_STEP_MS);
                waited = next;
                if due {
                    print!(".");
                    let _ = io::stdout().flush();
                    printed_flag.fetch_add(1, AtomicOrdering::Relaxed);
                }
            }
        });
        Self { stop, printed, handle: Some(handle) }
    }
}

impl Drop for Dots {
    fn drop(&mut self) {
        self.stop.store(true, AtomicOrdering::Relaxed);
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
        if self.printed.load(AtomicOrdering::Relaxed) > 0 {
            println!();
            let _ = io::stdout().flush();
        }
    }
}

fn next_dot(waited_ms: u64, step_ms: u64) -> (u64, bool) {
    let waited = waited_ms.saturating_add(step_ms);
    if waited >= DOT_EVERY_MS { (0, true) } else { (waited, false) }
}

fn render_row(
    repo: &ManagedRepo,
    name_width: usize,
    status_width: usize,
    git_width: usize,
    sigil_width: usize,
    layout: Layout,
    mark_name: bool,
) -> String {
    let not_found = matches!(repo.status, RepoStatus::NotFound);
    let plain_prefix = prefix(repo, name_width, layout.show_drive, false);
    let prefix = if mark_name && layout.color && !not_found {
        paint_name_suffix(&plain_prefix, &repo.name, name_width)
    } else {
        prefix(repo, name_width, layout.show_drive, layout.color)
    };
    let git = if not_found {
        String::new()
    } else {
        pad_right(&git_text(&repo.git), git_width)
    };
    let sigil = template_sigil(repo, not_found, layout.color);
    let status_label = crate::text::status_label(&repo.status);
    let status_body = if not_found {
        status_label.clone()
    } else {
        paint(&status_label, status_color(&repo.status), layout.color)
    };
    let status = format!(
        "{status_body}{}",
        " ".repeat(status_width.saturating_sub(width(&status_label)))
    );
    let git_col = if not_found { 0 } else { git_width };
    let sigil_col = if sigil_width == 0 { 0 } else { 1 + sigil_width };
    let fixed = width(&plain_prefix) + 2 + status_width + 2 + git_col + sigil_col;
    let budget = layout.width.saturating_sub(fixed + 1);
    let bars = if not_found {
        String::new()
    } else {
        render_bars(&repo.tasks, budget, layout.color)
    };
    let git = if sigil_width == 0 {
        git
    } else {
        let pad = sigil_width.saturating_sub(width(template_sigil_text(repo)));
        format!("{git} {sigil}{}", " ".repeat(pad))
    };
    let line = if bars.is_empty() {
        if git.is_empty() {
            format!("{prefix}  {status}")
        } else {
            format!("{prefix}  {status}  {git}")
        }
    } else {
        format!("{prefix}  {status}  {git} {bars}")
    };
    if not_found {
        paint(&line, RED, layout.color)
    } else {
        line
    }
}

fn paths_match(left: &Path, right: &Path) -> bool {
    let left = crate::config::plain_path(left.to_path_buf());
    let right = crate::config::plain_path(right.to_path_buf());
    if left == right {
        return true;
    }
    cfg!(windows) && left.to_string_lossy().eq_ignore_ascii_case(&right.to_string_lossy())
}

fn paint_name_suffix(plain: &str, name: &str, name_width: usize) -> String {
    let padded = pad_right(name, name_width);
    let head_len = plain.len().saturating_sub(padded.len());
    let gap = name_width.saturating_sub(width(name));
    format!(
        "{}{LIGHT_YELLOW}{name}{RESET}{}",
        &plain[..head_len],
        " ".repeat(gap)
    )
}

fn prefix(repo: &ManagedRepo, name_width: usize, show_drive: bool, color: bool) -> String {
    let when = format_when(repo.updated_at.as_deref());
    let name = pad_right(&repo.name, name_width);
    let backup = backup_sigil(repo, matches!(repo.status, RepoStatus::NotFound), color);
    let stamp = if backup.is_empty() {
        when
    } else {
        format!("{when} {backup}")
    };
    if show_drive {
        let drive = drive_label(&repo.path).unwrap_or_else(|| "  ".to_string());
        format!("{stamp} {drive} {name}")
    } else {
        format!("{stamp} {name}")
    }
}

fn backup_sigil(repo: &ManagedRepo, not_found: bool, color: bool) -> String {
    let Some(state) = repo.backup.filter(|_| !not_found) else {
        return String::new();
    };
    paint(state.sigil(), state.color(), color)
}

pub(crate) fn format_when(raw: Option<&str>) -> String {
    let Some(raw) = raw.map(str::trim).filter(|text| text.len() >= 10) else {
        return " ".repeat(16);
    };
    let date = &raw[..10];
    if !date.as_bytes().iter().enumerate().all(|(i, b)| match i {
        4 | 7 => *b == b'-',
        _ => b.is_ascii_digit(),
    }) {
        return " ".repeat(16);
    }
    let hm = if raw.len() >= 16 && matches!(raw.as_bytes().get(10), Some(b'T') | Some(b' ')) {
        &raw[11..16]
    } else {
        "00:00"
    };
    format!("{date} {hm}")
}

fn drive_label(path: &Path) -> Option<String> {
    for component in path.components() {
        if let Component::Prefix(prefix) = component {
            if let Prefix::Disk(letter) = prefix.kind() {
                return Some(format!("{}:", letter as char));
            }
        }
    }
    None
}

fn template_sigil(repo: &ManagedRepo, not_found: bool, color: bool) -> String {
    let Some(sigil) = repo.template.filter(|_| !not_found) else {
        return String::new();
    };
    if sigil.yellow {
        paint(sigil.text, LIGHT_YELLOW, color)
    } else {
        sigil.text.to_string()
    }
}

fn template_sigil_text(repo: &ManagedRepo) -> &str {
    repo.template.map(|sigil| sigil.text).unwrap_or("")
}

fn git_text(info: &GitInfo) -> String {
    if info.host == GitHost::NoGit {
        return "G!".to_string();
    }
    if !info.has_remote {
        return if info.dirty {
            "R:! *".to_string()
        } else {
            "R:!".to_string()
        };
    }
    let remote = info.behind.map(|n| n.to_string()).unwrap_or_else(|| "-".to_string());
    let local = info.ahead.map(|n| n.to_string()).unwrap_or_else(|| "-".to_string());
    let mut text = format!("{} R:{remote} L:{local}", info.host.sigil());
    if info.dirty {
        text.push_str(" *");
    }
    text
}

#[derive(Clone, Copy)]
enum Bar {
    Todo,
    Doing,
    Done,
}

fn render_bars(tasks: &TaskCounts, budget: usize, color: bool) -> String {
    let parts = [
        (tasks.todo, crate::text::TaskWord::Todo, Bar::Todo),
        (tasks.doing, crate::text::TaskWord::Doing, Bar::Doing),
        (tasks.done, crate::text::TaskWord::Done, Bar::Done),
    ];
    let visible: Vec<_> = parts.into_iter().filter(|(count, _, _)| *count > 0).collect();
    if visible.is_empty() || budget == 0 {
        return String::new();
    }
    let widths = proportional(budget, &visible.iter().map(|(count, _, _)| *count).collect::<Vec<_>>());
    let mut out = String::new();
    for ((count, label, kind), bar_width) in visible.into_iter().zip(widths) {
        if bar_width == 0 {
            continue;
        }
        let body = bar_body(count, label, bar_width);
        out.push_str(&paint_bar(&body, kind, color));
    }
    out
}

fn bar_body(count: u32, word: crate::text::TaskWord, bar_width: usize) -> String {
    let full = crate::text::task_bar_full(count, word);
    let typed = crate::text::task_bar_typed(count, word);
    let short = format!(" {count} ");
    let text = if width(&full) <= bar_width {
        full
    } else if width(&typed) <= bar_width {
        typed
    } else if width(&short) <= bar_width {
        short
    } else {
        String::new()
    };
    pad_right(&text, bar_width)
}

fn proportional(inner: usize, counts: &[u32]) -> Vec<usize> {
    let total: u64 = counts.iter().map(|count| u64::from(*count)).sum();
    if counts.is_empty() || total == 0 || inner == 0 {
        return vec![0; counts.len()];
    }
    let mut widths = Vec::with_capacity(counts.len());
    let mut used = 0usize;
    let mut remainders = Vec::with_capacity(counts.len());
    for (index, count) in counts.iter().enumerate() {
        let product = (inner as u64) * u64::from(*count);
        let share = (product / total) as usize;
        widths.push(share);
        used += share;
        remainders.push((product % total, index));
    }
    remainders.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    let mut left = inner - used;
    for (_, index) in remainders {
        if left == 0 {
            break;
        }
        widths[index] += 1;
        left -= 1;
    }
    widths
}

fn header(color: bool) -> String {
    paint(crate::text::header_title(), BRIGHT_WHITE, color)
}

pub(crate) fn status_color(status: &RepoStatus) -> &'static str {
    match status {
        RepoStatus::Active => LIGHT_BLUE,
        RepoStatus::Late => LIGHT_YELLOW,
        RepoStatus::Inactive => RED,
        RepoStatus::Forgotten => GRAY,
        RepoStatus::NoInfo => DARK_GRAY,
        RepoStatus::NoTasks | RepoStatus::Custom(_) => BRIGHT_WHITE,
        RepoStatus::NotFound => RED,
    }
}

pub(crate) fn paint(text: &str, code: &str, color: bool) -> String {
    if !color {
        return text.to_string();
    }
    format!("{code}{text}{RESET}")
}

pub(crate) fn paint_task(text: &str, kind: TaskTone, color: bool) -> String {
    let kind = match kind {
        TaskTone::Todo => Bar::Todo,
        TaskTone::Doing => Bar::Doing,
        TaskTone::Done => Bar::Done,
    };
    paint_bar(text, kind, color)
}

pub(crate) enum TaskTone {
    Todo,
    Doing,
    Done,
}

fn paint_bar(text: &str, kind: Bar, color: bool) -> String {
    if !color {
        return fill_bar(text);
    }
    let (fg, bg) = match kind {
        Bar::Todo => (BLACK, BG_YELLOW),
        Bar::Doing => (BRIGHT_WHITE, BG_BLUE),
        Bar::Done => (BLACK, BG_GREEN),
    };
    format!("{fg}{bg}{text}{RESET}")
}

/// Sem fundo, o miolo vazio da barra vira `|`. O espaço antes do texto e o espaço logo depois ficam.
fn fill_bar(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    if chars.is_empty() {
        return String::new();
    }
    let mut out = chars.clone();
    if let Some(last_text) = chars.iter().rposition(|ch| *ch != ' ') {
        for slot in out.iter_mut().skip(last_text + 2) {
            *slot = '|';
        }
    } else if chars.len() >= 2 {
        for slot in out.iter_mut().take(chars.len() - 1).skip(1) {
            *slot = '|';
        }
    }
    out.into_iter().collect()
}

fn pad_right(text: &str, target: usize) -> String {
    let mut out = text.to_string();
    let current = width(text);
    if current < target {
        out.push_str(&" ".repeat(target - current));
    }
    out
}

fn width(text: &str) -> usize {
    UnicodeWidthStr::width(text)
}

fn cmp_updated(a: &ManagedRepo, b: &ManagedRepo) -> Ordering {
    match (&a.updated_at, &b.updated_at) {
        (Some(a), Some(b)) => b.cmp(a),
        (Some(_), None) => Ordering::Less,
        (None, Some(_)) => Ordering::Greater,
        (None, None) => Ordering::Equal,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::TemplateSigil;
    use std::path::PathBuf;

    fn repo(
        name: &str,
        path: &str,
        status: RepoStatus,
        tasks: TaskCounts,
        git: GitInfo,
        updated_at: Option<&str>,
    ) -> ManagedRepo {
        ManagedRepo {
            name: name.to_string(),
            path: PathBuf::from(path),
            git,
            tasks,
            status,
            updated_at: updated_at.map(str::to_string),
            template: None,
            backup: None,
            category: String::new(),
        }
    }

    fn git(host: GitHost, has_remote: bool, ahead: Option<u32>, behind: Option<u32>, dirty: bool) -> GitInfo {
        GitInfo { host, ahead, behind, dirty, has_remote }
    }

    fn column_of(line: &str, needle: &str) -> usize {
        let start = line.find(needle).unwrap();
        width(&line[..start])
    }

    #[test]
    fn an_outdated_name_is_yellow_and_the_rest_of_the_row_stays() {
        let repos = vec![repo(
            "cast",
            r"D:\proj\cast",
            RepoStatus::Active,
            TaskCounts::default(),
            git(GitHost::GitHub, true, Some(0), Some(0), false),
            Some("2026-12-11T22:15:00-03:00"),
        )];
        let updates = vec![PathBuf::from(r"D:\proj\cast")];
        let colored = render_marked(&repos, Layout { width: 120, color: true, show_drive: true }, &updates);
        let line = colored.lines().next().unwrap();
        let name_at = line.find("cast").unwrap();
        let yellow = line.find(LIGHT_YELLOW).unwrap();
        let reset = line.find(RESET).unwrap();
        let status = line.find("ACTIVE").unwrap();
        assert!(yellow < name_at && name_at < reset && reset < status);
        assert!(line.contains(LIGHT_BLUE));
        let plain = render_marked(&repos, Layout { width: 120, color: false, show_drive: true }, &updates);
        assert!(!plain.contains(LIGHT_YELLOW));
        assert!(plain.contains("cast"));
        let other = render_marked(
            &repos,
            Layout { width: 120, color: true, show_drive: true },
            &[PathBuf::from(r"D:\proj\other")],
        );
        assert!(!other.contains(LIGHT_YELLOW));
        let marked = mark_repo_name(PathBuf::from(r"D:\proj\cast").as_path(), true);
        assert!(marked.starts_with(r"D:\proj\"));
        assert!(marked.contains(LIGHT_YELLOW));
        assert!(marked.contains("cast"));
        assert_eq!(
            mark_repo_name(PathBuf::from(r"D:\proj\cast").as_path(), false),
            r"D:\proj\cast"
        );
    }

    #[test]
    fn a_template_sigil_follows_git_and_extends_the_legend() {
        let mut listed = repo(
            "cast",
            r"D:\proj\cast",
            RepoStatus::Active,
            TaskCounts::default(),
            git(GitHost::GitHub, true, Some(0), Some(0), false),
            Some("2026-12-11T22:15:00-03:00"),
        );
        listed.template = Some(TemplateSigil { text: "T^", yellow: true });
        let repos = vec![listed];
        let colored = render_marked(&repos, Layout { width: 160, color: true, show_drive: false }, &[]);
        let line = colored.lines().next().unwrap();
        let git_at = line.find("GH").unwrap();
        let sigil_at = line.find("T^").unwrap();
        assert!(git_at < sigil_at);
        assert!(colored.contains(LIGHT_YELLOW));
        assert!(colored.contains(crate::text::template_legend()));
        let plain = render_marked(&repos, Layout { width: 160, color: false, show_drive: false }, &[]);
        assert!(plain.contains("T^"));
        assert!(!plain.contains(LIGHT_YELLOW));
        assert!(plain.contains(crate::text::template_legend()));
        let lines: Vec<_> = plain.lines().collect();
        assert_eq!(lines[lines.len() - 2], crate::text::git_legend());
        assert_eq!(lines[lines.len() - 1], crate::text::template_legend());
    }

    #[test]
    fn bars_align_when_template_sigils_have_different_widths() {
        let tasks = TaskCounts { todo: 1, doing: 0, done: 0 };
        let git = git(GitHost::GitHub, true, Some(0), Some(0), false);
        let mut current = repo(
            "current",
            r"D:\proj\current",
            RepoStatus::Active,
            tasks,
            git.clone(),
            Some("2026-12-11T22:15:00-03:00"),
        );
        current.template = Some(TemplateSigil { text: "T", yellow: false });
        let mut outdated = repo(
            "outdated",
            r"D:\proj\outdated",
            RepoStatus::Active,
            tasks,
            git,
            Some("2026-12-11T22:15:00-03:00"),
        );
        outdated.template = Some(TemplateSigil { text: "T^", yellow: true });
        let plain = render(&[current, outdated], Layout { width: 160, color: false, show_drive: false });
        let lines: Vec<_> = plain.lines().collect();
        assert_eq!(column_of(lines[0], "task"), column_of(lines[1], "task"));
        assert!(lines[0].contains(" T "));
        assert!(lines[1].contains(" T^"));
    }

    #[test]
    fn bars_align_when_git_columns_have_different_widths() {
        let tasks = TaskCounts { todo: 1, doing: 0, done: 0 };
        let mut dirty = repo(
            "dirty",
            r"D:\proj\dirty",
            RepoStatus::Active,
            tasks,
            git(GitHost::GitHub, true, Some(0), Some(0), true),
            Some("2026-12-11T22:15:00-03:00"),
        );
        dirty.template = Some(TemplateSigil { text: "T", yellow: false });
        let mut clean = repo(
            "clean",
            r"D:\proj\clean",
            RepoStatus::Active,
            tasks,
            git(GitHost::GitHub, true, Some(0), Some(0), false),
            Some("2026-12-11T22:15:00-03:00"),
        );
        clean.template = Some(TemplateSigil { text: "T", yellow: false });
        let mut noremote = repo(
            "noremote",
            r"D:\proj\noremote",
            RepoStatus::Active,
            tasks,
            git(GitHost::Other, false, None, None, false),
            Some("2026-12-11T22:15:00-03:00"),
        );
        noremote.template = Some(TemplateSigil { text: "T", yellow: false });
        let plain = render(
            &[dirty, clean, noremote],
            Layout { width: 160, color: false, show_drive: false },
        );
        let lines: Vec<_> = plain.lines().collect();
        assert_eq!(column_of(lines[0], " T "), column_of(lines[1], " T "));
        assert_eq!(column_of(lines[1], " T "), column_of(lines[2], " T "));
        assert_eq!(column_of(lines[0], "task"), column_of(lines[1], "task"));
        assert_eq!(column_of(lines[1], "task"), column_of(lines[2], "task"));
        assert!(lines[0].contains("GH R:0 L:0 * T"));
        assert!(lines[1].contains("GH R:0 L:0   T"));
        assert!(lines[2].contains("R:!"));
    }

    #[test]
    fn legend_splits_template_and_backup_onto_the_second_line() {
        let mut listed = repo(
            "cast",
            r"D:\proj\cast",
            RepoStatus::Active,
            TaskCounts::default(),
            git(GitHost::GitHub, true, Some(0), Some(0), false),
            Some("2026-12-11T22:15:00-03:00"),
        );
        listed.template = Some(TemplateSigil { text: "T", yellow: false });
        listed.backup = Some(crate::backup::BackupState::None);
        let text = render(&[listed], Layout { width: 160, color: false, show_drive: false });
        let lines: Vec<_> = text.lines().collect();
        assert_eq!(lines[lines.len() - 2], crate::text::git_legend());
        assert_eq!(
            lines[lines.len() - 1],
            format!("{}, {}", crate::text::template_legend(), crate::text::backup_legend())
        );
        assert!(!lines[lines.len() - 2].contains("T template"));
    }

    #[test]
    fn names_align_and_are_never_cut() {
        let repos = vec![
            repo("ab", "D:/ab", RepoStatus::Active, TaskCounts { todo: 1, doing: 0, done: 0 }, git(GitHost::GitHub, true, Some(0), Some(0), false), Some("2026-12-11T22:15:00-03:00")),
            repo("你", "D:/wide", RepoStatus::Late, TaskCounts::default(), git(GitHost::NoGit, false, None, None, false), Some("2026-12-01T08:00:00Z")),
            repo("nome-que-nao-pode-sumir", "D:/long", RepoStatus::NoInfo, TaskCounts::default(), git(GitHost::NoGit, false, None, None, false), None),
        ];
        let narrow = render(&repos, Layout { width: 12, color: false, show_drive: false });
        assert!(narrow.contains("nome-que-nao-pode-sumir"));
        let lines: Vec<_> = narrow.lines().collect();
        let status_at = [
            column_of(lines[0], "ACTIVE"),
            column_of(lines[1], "LATE"),
            column_of(lines[2], "NO INFO"),
        ];
        assert_eq!(status_at[0], status_at[1]);
        assert_eq!(status_at[1], status_at[2]);
        assert!(lines[0].contains("2026-12-11 22:15"));
        assert!(lines[0].contains("ab"));
        assert!(lines[1].contains("你"));
    }

    #[test]
    fn bars_shrink_before_the_name() {
        let repos = vec![repo(
            "repo",
            "D:/repo",
            RepoStatus::Active,
            TaskCounts { todo: 9, doing: 2, done: 4 },
            git(GitHost::GitHub, true, Some(1), Some(3), true),
            Some("2026-12-11T22:15:00Z"),
        )];
        let wide = render(&repos, Layout { width: 160, color: false, show_drive: false });
        assert!(wide.contains(" 9 tasks to-do "));
        assert!(wide.contains(" 2 tasks doing "));
        assert!(wide.contains(" 4 tasks done "));
        let narrow = render(&repos, Layout { width: 60, color: false, show_drive: false });
        assert!(narrow.contains("repo"));
        assert!(narrow.contains(" 9 to-do "));
        assert!(narrow.contains(" 4 "));
        assert!(!narrow.contains("tasks"));
    }

    #[test]
    fn bars_take_the_share_of_the_tasks() {
        assert_eq!(proportional(80, &[2, 6]), vec![20, 60]);
        assert_eq!(proportional(79, &[2, 6]), vec![20, 59]);
        let joined = render_bars(&TaskCounts { todo: 2, doing: 0, done: 6 }, 80, false);
        assert_eq!(joined.len(), 80);
        assert!(joined.contains("2 tasks to-do"));
        assert!(joined.contains("6 tasks done"));
        let repos = vec![repo(
            "guia-web",
            "D:/guia-web",
            RepoStatus::Forgotten,
            TaskCounts { todo: 2, doing: 0, done: 6 },
            git(GitHost::Other, true, Some(0), Some(0), false),
            Some("2026-03-24T19:06:00Z"),
        )];
        let text = render(&repos, Layout { width: 120, color: false, show_drive: false });
        let line = text.lines().next().unwrap();
        assert!(line.contains("guia-web  FORGOTTEN  G2 R:0 L:0 "));
        assert!(line.find("G2 R:0 L:0").unwrap() < line.find("2 tasks to-do").unwrap());
        let todo = line.find("2 tasks to-do").unwrap();
        let done = line.find("6 tasks done").unwrap();
        let todo_width = done - todo;
        let done_width = line.len() - done;
        assert!(done_width > todo_width * 2, "done {done_width} todo {todo_width}");
    }

    #[test]
    fn a_short_bar_keeps_the_state_before_dropping_to_the_number() {
        assert_eq!(bar_body(7, crate::text::TaskWord::Todo, 15), " 7 tasks to-do ");
        assert_eq!(bar_body(7, crate::text::TaskWord::Todo, 9), " 7 to-do ");
        assert_eq!(bar_body(7, crate::text::TaskWord::Todo, 3), " 7 ");
        let tight = bar_body(7, crate::text::TaskWord::Todo, 8);
        assert_eq!(tight.len(), 8);
        assert!(tight.starts_with(" 7 "));
        assert!(!tight.contains("to-do"));
        assert!(!bar_body(7, crate::text::TaskWord::Todo, 9).starts_with("  "));
        assert_eq!(fill_bar(" 7 to-do    "), " 7 to-do |||");
        assert_eq!(fill_bar(" 7 "), " 7 ");
        assert_eq!(fill_bar("     "), " ||| ");
    }

    #[test]
    fn opening_is_the_title_line() {
        let text = opening(true);
        let header = text.lines().next().unwrap();
        let managed = header.find("REPOSITORY MANAGER").unwrap();
        assert!(header.find(BRIGHT_WHITE).unwrap() < managed);
        assert!(!header.contains("Eduardo"));
        assert!(!header.contains(" by "));
        assert_eq!(text.lines().nth(1), None);
        assert!(text.ends_with('\n'));
        assert!(!text.ends_with("\n\n"));
        assert_eq!(opening(false), "REPOSITORY MANAGER\n");
    }

    #[test]
    fn info_warn_and_error_keep_their_colors() {
        assert!(paint_info("created", true).contains(LIGHT_BLUE));
        assert!(paint_warn("WARN", true).contains(LIGHT_YELLOW));
        assert!(paint_error("FAIL", true).contains(RED));
        assert_eq!(paint_info("created", false), "created");
        assert_eq!(paint_warn("WARN", false), "WARN");
        assert_eq!(paint_error("FAIL", false), "FAIL");
    }

    #[test]
    fn a_missing_repo_is_a_red_row_without_git() {
        let repos = vec![repo(
            "gone",
            r"D:\proj\gone",
            RepoStatus::NotFound,
            TaskCounts::default(),
            git(GitHost::NoGit, false, None, None, false),
            None,
        )];
        let plain = render(&repos, Layout { width: 80, color: false, show_drive: true });
        let line = plain.lines().next().unwrap();
        assert!(line.contains("D:"));
        assert!(line.contains("gone"));
        assert!(line.contains("NOT FOUND"));
        assert!(!line.contains("G!"));
        assert!(!line.contains("202"));
        let colored = render(&repos, Layout { width: 80, color: true, show_drive: true });
        let red_at = colored.find(RED).unwrap();
        let name_at = colored.find("gone").unwrap();
        let status_at = colored.find("NOT FOUND").unwrap();
        assert!(red_at < name_at && name_at < status_at);
    }

    #[test]
    fn a_dot_is_due_once_per_second() {
        let (waited, due) = next_dot(0, 50);
        assert_eq!((waited, due), (50, false));
        let (waited, due) = next_dot(950, 50);
        assert_eq!((waited, due), (0, true));
        let (waited, due) = next_dot(0, 1000);
        assert_eq!((waited, due), (0, true));
    }

    #[test]
    fn header_and_status_colors() {
        let repos = vec![repo(
            "repo",
            "D:/repo",
            RepoStatus::Active,
            TaskCounts { todo: 1, doing: 0, done: 0 },
            git(GitHost::GitHub, true, Some(0), Some(0), false),
            Some("2026-12-11T00:00:00Z"),
        )];
        let colored = render(&repos, Layout { width: 120, color: true, show_drive: false });
        assert!(colored.contains(&format!("{LIGHT_BLUE}ACTIVE{RESET}")));
        assert!(colored.contains(BG_YELLOW));
        assert!(colored.contains(BLACK));
        let plain = render(&repos, Layout { width: 120, color: false, show_drive: false });
        assert!(!plain.contains('\u{1b}'));
    }

    #[test]
    fn git_column_covers_sigils() {
        let repos = vec![
            repo("nogit", "D:/a", RepoStatus::NoInfo, TaskCounts::default(), git(GitHost::NoGit, false, None, None, true), None),
            repo("noremote", "D:/b", RepoStatus::Active, TaskCounts::default(), git(GitHost::Other, false, None, None, false), Some("2026-12-11T00:00:00Z")),
            repo("dirty", "D:/c", RepoStatus::Late, TaskCounts::default(), git(GitHost::Other, false, None, None, true), Some("2026-12-01T00:00:00Z")),
            repo("both", "D:/d", RepoStatus::Inactive, TaskCounts::default(), git(GitHost::Other, true, None, None, false), Some("2026-10-01T00:00:00Z")),
            repo("hub", "D:/e", RepoStatus::Forgotten, TaskCounts::default(), git(GitHost::GitHub, true, Some(2), Some(4), true), Some("2025-01-01T00:00:00Z")),
            repo("other", "D:/f", RepoStatus::Active, TaskCounts::default(), git(GitHost::External, true, Some(0), Some(0), false), Some("2026-12-11T00:00:00Z")),
        ];
        let text = render(&repos, Layout { width: 140, color: false, show_drive: false });
        let lines: Vec<_> = text.lines().collect();
        assert!(lines[0].trim_end().ends_with("G!"));
        assert!(!lines[0].contains("R:"));
        assert!(lines[1].trim_end().ends_with("R:!"));
        assert!(lines[2].trim_end().ends_with("R:! *"));
        assert!(lines[3].contains("G2 R:- L:-"));
        assert!(lines[4].contains("GH R:4 L:2 *"));
        assert!(lines[5].contains("GX R:0 L:0"));
        assert_eq!(
            column_of(lines[1], "R:!"),
            column_of(lines[4], "GH")
        );
        assert_eq!(lines.last().copied(), Some(crate::text::git_legend()));
    }

    #[test]
    fn sort_updated_is_newest_first_and_accepts_more_fields() {
        let mut repos = vec![
            repo("b", "D:/b", RepoStatus::Late, TaskCounts::default(), git(GitHost::NoGit, false, None, None, false), Some("2026-12-01T00:00:00Z")),
            repo("a", "D:/a", RepoStatus::Active, TaskCounts::default(), git(GitHost::NoGit, false, None, None, false), Some("2026-12-11T00:00:00Z")),
            repo("c", "D:/c", RepoStatus::NoInfo, TaskCounts::default(), git(GitHost::NoGit, false, None, None, false), None),
        ];
        sort_repos(&mut repos, "updated");
        assert_eq!(repos.iter().map(|r| r.name.as_str()).collect::<Vec<_>>(), ["a", "b", "c"]);
        sort_repos(&mut repos, "name");
        assert_eq!(repos.iter().map(|r| r.name.as_str()).collect::<Vec<_>>(), ["a", "b", "c"]);
        sort_repos(&mut repos, "status,name");
        assert_eq!(repos[0].status, RepoStatus::Active);
    }

    #[test]
    fn sort_category_groups_alphabetically_and_leaves_empty_last() {
        let mut repos = vec![
            repo("plain", "D:/plain", RepoStatus::Active, TaskCounts::default(), git(GitHost::NoGit, false, None, None, false), Some("2026-12-12T00:00:00Z")),
            repo("zeta", "D:/zeta", RepoStatus::Active, TaskCounts::default(), git(GitHost::NoGit, false, None, None, false), Some("2026-12-01T00:00:00Z")),
            repo("alpha", "D:/alpha", RepoStatus::Active, TaskCounts::default(), git(GitHost::NoGit, false, None, None, false), Some("2026-12-11T00:00:00Z")),
        ];
        repos[1].category = "software".to_string();
        repos[2].category = "devices".to_string();
        sort_repos(&mut repos, "category");
        assert_eq!(repos.iter().map(|item| item.name.as_str()).collect::<Vec<_>>(), ["alpha", "zeta", "plain"]);
        let text = render_grouped(&repos, Layout { width: 120, color: false, show_drive: false }, &[]);
        let lines: Vec<_> = text.lines().collect();
        assert_eq!(lines[0], "devices");
        assert!(lines[1].contains("alpha"));
        assert_eq!(lines[2], "software");
        assert!(lines[3].contains("zeta"));
        assert_eq!(lines[4], crate::text::no_category());
        assert!(lines[5].contains("plain"));
        assert!(sorts_by_category("category"));
        assert!(sorts_by_category("category,name"));
        assert!(!sorts_by_category("name,category"));
    }

    #[cfg(windows)]
    #[test]
    fn windows_drive_is_reserved() {
        let repos = vec![repo(
            "repo",
            r"D:\proj\repo",
            RepoStatus::Active,
            TaskCounts::default(),
            git(GitHost::GitLab, true, Some(0), Some(0), false),
            Some("2026-12-11T01:02:00Z"),
        )];
        let text = render(&repos, Layout { width: 100, color: false, show_drive: true });
        assert!(text.contains("2026-12-11 01:02 D: repo"));
        assert!(text.contains("GL R:0 L:0"));
    }

    #[test]
    fn color_flag_follows_tty_and_no_color() {
        assert!(!accepts_color(true, true, Some("xterm-256color")));
        assert!(!accepts_color(false, false, Some("xterm-256color")));
        assert!(accepts_color(false, true, Some("xterm-256color")));
        assert!(accepts_color(false, true, None));
        assert!(!accepts_color(false, true, Some("dumb")));
    }
}
