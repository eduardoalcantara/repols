//! Render da lista. A largura entra como parâmetro para o teste não depender do terminal.

use std::cmp::Ordering;
use std::path::{Component, Path, Prefix};

use unicode_width::UnicodeWidthStr;

use crate::domain::{GitHost, GitInfo, ManagedRepo, RepoStatus, TaskCounts};

const RESET: &str = "\u{1b}[0m";
const BRIGHT_WHITE: &str = "\u{1b}[97m";
const DARK_GRAY: &str = "\u{1b}[90m";
const DARK_GREEN: &str = "\u{1b}[32m";
const LIGHT_BLUE: &str = "\u{1b}[94m";
const LIGHT_YELLOW: &str = "\u{1b}[93m";
const RED: &str = "\u{1b}[31m";
const GRAY: &str = "\u{1b}[37m";
const BLACK: &str = "\u{1b}[30m";
const BG_ORANGE: &str = "\u{1b}[48;5;208m";
const BG_BLUE: &str = "\u{1b}[44m";
const BG_GREEN: &str = "\u{1b}[42m";

#[derive(Debug, Clone, Copy)]
pub struct Layout {
    pub width: usize,
    pub color: bool,
    pub show_drive: bool,
}

pub fn render(repos: &[ManagedRepo], layout: Layout) -> String {
    let mut out = header(layout.color);
    out.push('\n');
    if repos.is_empty() {
        return out;
    }
    let name_width = repos.iter().map(|repo| width(&repo.name)).max().unwrap_or(0);
    let status_width = repos
        .iter()
        .map(|repo| width(repo.status.label()))
        .max()
        .unwrap_or(0);
    for repo in repos {
        out.push_str(&render_row(repo, name_width, status_width, layout));
        out.push('\n');
    }
    out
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
                _ => Ordering::Equal,
            };
            if order != Ordering::Equal {
                break;
            }
        }
        if order == Ordering::Equal {
            a.name.cmp(&b.name)
        } else {
            order
        }
    });
}

pub fn terminal_width() -> usize {
    crossterm::terminal::size()
        .map(|(columns, _)| columns as usize)
        .unwrap_or(80)
}

pub fn color_enabled(no_color: bool, is_tty: bool) -> bool {
    !no_color && is_tty
}

fn render_row(repo: &ManagedRepo, name_width: usize, status_width: usize, layout: Layout) -> String {
    let prefix = prefix(repo, name_width, layout.show_drive);
    let git = git_text(&repo.git);
    let status_label = repo.status.label();
    let status = format!(
        "{}{}",
        paint(status_label, status_color(&repo.status), layout.color),
        " ".repeat(status_width.saturating_sub(width(status_label)))
    );
    let fixed = width(&prefix) + 1 + status_width + 1 + width(&git);
    let budget = layout.width.saturating_sub(fixed + 1);
    let bars = render_bars(&repo.tasks, budget, layout.color);
    if bars.is_empty() {
        format!("{prefix} {status} {git}")
    } else {
        format!("{prefix} {status} {bars} {git}")
    }
}

fn prefix(repo: &ManagedRepo, name_width: usize, show_drive: bool) -> String {
    let when = format_when(repo.updated_at.as_deref());
    let name = pad_right(&repo.name, name_width);
    if show_drive {
        let drive = drive_label(&repo.path).unwrap_or_else(|| "  ".to_string());
        format!("{when} {drive} {name}")
    } else {
        format!("{when} {name}")
    }
}

fn format_when(raw: Option<&str>) -> String {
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
        (tasks.todo, "to-do", Bar::Todo),
        (tasks.doing, "doing", Bar::Doing),
        (tasks.done, "done", Bar::Done),
    ];
    let visible: Vec<_> = parts.into_iter().filter(|(count, _, _)| *count > 0).collect();
    if visible.is_empty() || budget == 0 {
        return String::new();
    }
    let widths = split_budget(budget, visible.len());
    let mut out = String::new();
    for ((count, label, kind), bar_width) in visible.into_iter().zip(widths) {
        if bar_width == 0 {
            continue;
        }
        if !out.is_empty() {
            out.push(' ');
        }
        let body = bar_body(count, label, bar_width);
        out.push_str(&paint_bar(&body, kind, color));
    }
    out
}

fn bar_body(count: u32, label: &str, bar_width: usize) -> String {
    let full = format!(" {count} tasks {label} ");
    let short = format!("  {count} ");
    let text = if width(&full) <= bar_width {
        full
    } else if width(&short) <= bar_width {
        short
    } else {
        String::new()
    };
    pad_right(&text, bar_width)
}

fn split_budget(budget: usize, n: usize) -> Vec<usize> {
    if n == 0 {
        return Vec::new();
    }
    let gaps = n - 1;
    let inner = budget.saturating_sub(gaps);
    let base = inner / n;
    let mut extra = inner % n;
    let mut widths = vec![base; n];
    for slot in widths.iter_mut().rev() {
        if extra == 0 {
            break;
        }
        *slot += 1;
        extra -= 1;
    }
    widths
}

fn header(color: bool) -> String {
    format!(
        "{} {} {}",
        paint("MANAGED REPOSITORIES", BRIGHT_WHITE, color),
        paint("by", DARK_GRAY, color),
        paint("Eduardo Alcântara", DARK_GREEN, color)
    )
}

fn status_color(status: &RepoStatus) -> &'static str {
    match status {
        RepoStatus::Active => LIGHT_BLUE,
        RepoStatus::Late => LIGHT_YELLOW,
        RepoStatus::Inactive => RED,
        RepoStatus::Forgotten => GRAY,
        RepoStatus::NoInfo => DARK_GRAY,
        RepoStatus::NoTasks | RepoStatus::Custom(_) => BRIGHT_WHITE,
    }
}

fn paint(text: &str, code: &str, color: bool) -> String {
    if !color {
        return text.to_string();
    }
    format!("{code}{text}{RESET}")
}

fn paint_bar(text: &str, kind: Bar, color: bool) -> String {
    if !color {
        return text.to_string();
    }
    let (fg, bg) = match kind {
        Bar::Todo => (BLACK, BG_ORANGE),
        Bar::Doing => (BRIGHT_WHITE, BG_BLUE),
        Bar::Done => (BLACK, BG_GREEN),
    };
    format!("{fg}{bg}{text}{RESET}")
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
    fn names_align_and_are_never_cut() {
        let repos = vec![
            repo("ab", "D:/ab", RepoStatus::Active, TaskCounts { todo: 1, doing: 0, done: 0 }, git(GitHost::GitHub, true, Some(0), Some(0), false), Some("2026-12-11T22:15:00-03:00")),
            repo("你", "D:/wide", RepoStatus::Late, TaskCounts::default(), git(GitHost::NoGit, false, None, None, false), Some("2026-12-01T08:00:00Z")),
            repo("nome-que-nao-pode-sumir", "D:/long", RepoStatus::NoInfo, TaskCounts::default(), git(GitHost::NoGit, false, None, None, false), None),
        ];
        let narrow = render(&repos, Layout { width: 12, color: false, show_drive: false });
        assert!(narrow.contains("nome-que-nao-pode-sumir"));
        let lines: Vec<_> = narrow.lines().skip(1).collect();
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
        assert!(narrow.contains("  9 "));
        assert!(!narrow.contains("tasks"));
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
        let header = colored.lines().next().unwrap();
        let managed = header.find("MANAGED REPOSITORIES").unwrap();
        let by = header.find("by").unwrap();
        let author = header.find("Eduardo Alcântara").unwrap();
        assert!(header.find(BRIGHT_WHITE).unwrap() < managed);
        assert!(header.find(DARK_GRAY).unwrap() < by);
        assert!(header.find(DARK_GREEN).unwrap() < author);
        assert!(managed < by && by < author);
        assert!(colored.contains(&format!("{LIGHT_BLUE}ACTIVE{RESET}")));
        assert!(colored.contains(BG_ORANGE));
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
        ];
        let text = render(&repos, Layout { width: 140, color: false, show_drive: false });
        let lines: Vec<_> = text.lines().skip(1).collect();
        assert!(lines[0].ends_with("G!"));
        assert!(!lines[0].contains("R:"));
        assert!(lines[1].ends_with("R:!"));
        assert!(lines[2].ends_with("R:! *"));
        assert!(lines[3].contains("G2 R:- L:-"));
        assert!(lines[4].contains("GH R:4 L:2 *"));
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
        assert!(!color_enabled(true, true));
        assert!(!color_enabled(false, false));
        assert!(color_enabled(false, true));
    }
}
