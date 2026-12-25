//! Backup de repositório gerenciado. A config fica no `repols.json`.

pub mod ignore;

use std::fs;
use std::io::{self, IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant, SystemTime};

use crate::config::{plain_path, same_path, BackupEntry, Config};
use crate::menu::{self, YesNo};

use self::ignore::{Ignore, DEFAULT_IGNORE};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BackupState {
    None,
    Current,
    Outdated,
    Paused,
}

impl BackupState {
    pub fn sigil(self) -> &'static str {
        "BK"
    }

    pub fn color(self) -> &'static str {
        match self {
            Self::None => "\u{1b}[90m",
            Self::Current => "\u{1b}[32m",
            Self::Outdated => "\u{1b}[31m",
            Self::Paused => "\u{1b}[93m",
        }
    }
}

pub struct Request<'a> {
    pub target: Option<&'a str>,
    pub dest: Option<&'a str>,
    pub all: bool,
    pub unregister: bool,
    pub pause: bool,
    pub resume: bool,
    pub include_children: Option<bool>,
    pub delete_missing: Option<bool>,
    pub force: bool,
    pub quiet: bool,
    pub schedule: Option<bool>,
    pub color: bool,
    pub config_path: &'a Path,
}

pub fn run(req: Request<'_>) -> Result<(), String> {
    if let Some(on) = req.schedule {
        return schedule(on);
    }
    check_flags(&req)?;
    let mut config = Config::load_from(req.config_path)?;
    if req.all {
        return run_all(&mut config, &req);
    }
    let Some(target) = req.target else {
        return Err(crate::text::backup_needs_repo().to_string());
    };
    let repo = crate::view::resolve(target, &config.repos)?;
    let repo = plain_path(repo);
    if req.unregister {
        config.clear_backup(&repo);
        config.save_to(req.config_path)?;
        crate::render::begin_body("backup: antes do aviso de registro tirado");
        println!("{}", crate::render::paint_info(&crate::text::backup_unregistered(&repo.display().to_string()), req.color));
        return Ok(());
    }
    if req.pause {
        let entry = config.backup_mut(&repo).ok_or_else(|| crate::text::backup_missing(&repo.display().to_string()))?;
        entry.paused = true;
        config.save_to(req.config_path)?;
        crate::render::begin_body("backup: antes do aviso de pausa");
        println!("{}", crate::render::paint_info(&crate::text::backup_paused(&repo.display().to_string()), req.color));
        return Ok(());
    }
    if req.resume {
        let entry = config.backup_mut(&repo).ok_or_else(|| crate::text::backup_missing(&repo.display().to_string()))?;
        entry.paused = false;
        config.save_to(req.config_path)?;
        crate::render::begin_body("backup: antes do aviso de continuacao");
        println!("{}", crate::render::paint_info(&crate::text::backup_continued(&repo.display().to_string()), req.color));
        return Ok(());
    }
    let interactive = io::stdout().is_terminal() && io::stdin().is_terminal() && !req.quiet;
    let first = config.backups.is_empty();
    let was_configured = config.backup(&repo).is_some();
    if !was_configured || req.dest.is_some() || req.delete_missing.is_some() || req.include_children.is_some() {
        configure(&mut config, &repo, &req, interactive)?;
        config.save_to(req.config_path)?;
    }
    if first && interactive && cfg!(windows) {
        if ask_yes(crate::text::backup_schedule_ask(), req.color)? {
            schedule(true)?;
        }
    }
    if config.backup(&repo).is_none() {
        return Err(crate::text::backup_missing(&repo.display().to_string()));
    }
    let config_only = req.dest.is_some() || req.delete_missing.is_some() || req.include_children.is_some();
    if req.dest.is_some() {
        crate::render::begin_body("backup: antes do caminho gravado");
        println!("{}", crate::render::paint_info(&crate::text::backup_path_saved(&repo.display().to_string()), req.color));
    }
    if config_only {
        return Ok(());
    }
    let run_now = if interactive && !was_configured {
        ask_yes(crate::text::backup_run_now(), req.color)?
    } else {
        true
    };
    if run_now {
        copy_repo(&mut config, &repo, &req)?;
        config.save_to(req.config_path)?;
    }
    Ok(())
}

fn check_flags(req: &Request<'_>) -> Result<(), String> {
    if req.all && req.target.is_some() {
        return Err(crate::text::backup_all_with_repo().to_string());
    }
    if req.pause && req.resume {
        return Err(crate::text::backup_pause_continue().to_string());
    }
    if req.unregister && (req.dest.is_some() || req.pause || req.resume) {
        return Err(crate::text::backup_unregister_conflict().to_string());
    }
    if req.include_children == Some(true) && req.include_children == Some(false) {
        return Err(crate::text::backup_children_conflict().to_string());
    }
    Ok(())
}

fn run_all(config: &mut Config, req: &Request<'_>) -> Result<(), String> {
    let repos: Vec<PathBuf> = config
        .repos
        .iter()
        .filter(|path| config.backup(path).is_some_and(|entry| !entry.paused))
        .cloned()
        .collect();
    for repo in repos {
        copy_repo(config, &repo, req)?;
    }
    config.save_to(req.config_path)?;
    Ok(())
}

fn configure(
    config: &mut Config,
    repo: &Path,
    req: &Request<'_>,
    interactive: bool,
) -> Result<(), String> {
    let shown = repo.display().to_string();
    let dest = if let Some(path) = req.dest {
        PathBuf::from(path)
    } else if let Some(existing) = config.backup(repo) {
        existing.dest.clone()
    } else if interactive {
        crate::render::leading_blank("backup: antes do caminho");
        print!("{}", crate::text::backup_path_prompt());
        let _ = io::stdout().flush();
        let typed = read_line()?;
        let typed = typed.trim();
        if typed.is_empty() {
            return Err(crate::text::backup_missing(&shown));
        }
        PathBuf::from(typed)
    } else {
        return Err(crate::text::backup_missing(&shown));
    };
    fs::create_dir_all(&dest).map_err(|e| crate::text::backup_dest_failed(&dest.display().to_string(), &e.to_string()))?;
    ensure_bkpignore(repo, req.color)?;
    let delete_missing = if let Some(value) = req.delete_missing {
        value
    } else if let Some(existing) = config.backup(repo) {
        existing.delete_missing
    } else if interactive {
        ask_yes(crate::text::backup_delete_missing(), req.color)?
    } else {
        false
    };
    let children = find_children(repo);
    let include = if req.include_children == Some(true) {
        true
    } else if req.include_children == Some(false) {
        false
    } else if interactive && !children.is_empty() {
        ask_yes(crate::text::backup_include_children(), req.color)?
    } else {
        false
    };
    config.set_backup(
        repo,
        BackupEntry {
            dest: dest.clone(),
            delete_missing,
            paused: config.backup(repo).map(|entry| entry.paused).unwrap_or(false),
            last_ok: config.backup(repo).and_then(|entry| entry.last_ok.clone()),
        },
    );
    if include {
        let ask_path = interactive && req.include_children != Some(true);
        let mut pending = Vec::new();
        for child in children {
            if !config.contains(&child) && !config.repos.iter().any(|item| same_path(item, &child)) {
                crate::render::begin_body("backup: antes do aviso de filho fora do registro");
                println!("{}", crate::render::paint_info(&crate::text::backup_child_unmanaged(&child.display().to_string()), req.color));
                continue;
            }
            let relative = child.strip_prefix(repo).unwrap_or(&child);
            let suggested = dest.join(relative);
            let child_dest = if ask_path {
                crate::render::leading_blank("backup: antes do caminho do filho");
                print!("{}", crate::text::backup_child_path(&child.display().to_string()));
                let _ = io::stdout().flush();
                let typed = read_line()?;
                let typed = typed.trim();
                if typed.is_empty() {
                    return Err(crate::text::backup_child_empty().to_string());
                }
                PathBuf::from(typed)
            } else {
                suggested
            };
            pending.push((child, child_dest));
        }
        for (child, child_dest) in pending {
            register_child(config, repo, &child, &child_dest, false, req.color)?;
        }
    }
    Ok(())
}

fn register_child(
    config: &mut Config,
    _parent: &Path,
    child: &Path,
    parent_dest: &Path,
    ask_path: bool,
    color: bool,
) -> Result<(), String> {
    if !config.contains(child) && !config.repos.iter().any(|repo| same_path(repo, child)) {
        crate::render::begin_body("backup: antes do aviso de filho fora do registro");
        println!("{}", crate::render::paint_info(&crate::text::backup_child_unmanaged(&child.display().to_string()), color));
        return Ok(());
    }
    let dest = if ask_path {
        crate::render::leading_blank("backup: antes do caminho do filho registrado");
        print!("{}", crate::text::backup_child_path(&child.display().to_string()));
        let _ = io::stdout().flush();
        let typed = read_line()?;
        let typed = typed.trim();
        if typed.is_empty() {
            return Err(crate::text::backup_child_empty().to_string());
        }
        PathBuf::from(typed)
    } else {
        parent_dest.to_path_buf()
    };
    fs::create_dir_all(&dest).map_err(|e| crate::text::backup_dest_failed(&dest.display().to_string(), &e.to_string()))?;
    ensure_bkpignore(child, color)?;
    config.set_backup(
        child,
        BackupEntry {
            dest,
            delete_missing: false,
            paused: false,
            last_ok: None,
        },
    );
    Ok(())
}

fn copy_repo(config: &mut Config, repo: &Path, req: &Request<'_>) -> Result<(), String> {
    let Some(entry) = config.backup(repo).cloned() else {
        return Err(crate::text::backup_missing(&repo.display().to_string()));
    };
    if entry.paused {
        return Ok(());
    }
    fs::create_dir_all(&entry.dest)
        .map_err(|e| crate::text::backup_dest_failed(&entry.dest.display().to_string(), &e.to_string()))?;
    let ignore = Ignore::load(repo);
    let children = find_children(repo);
    warn_new_children(config, repo, &children, &entry.dest, req)?;
    let files = eligible_files(repo, &ignore, &children)?;
    crate::render::begin_body("backup: antes da copia");
    let screen = CopyScreen::start(req.color);
    let mut checked = 0usize;
    let mut updated = 0usize;
    let mut errors = 0usize;
    let mut copied_ok = true;
    for relative in &files {
        checked += 1;
        let source = repo.join(relative);
        let dest = entry.dest.join(relative);
        if let Some(parent) = dest.parent() {
            if let Err(error) = fs::create_dir_all(parent) {
                copied_ok = false;
                errors += 1;
                screen.line(&paint(
                    &crate::text::backup_file_copy_failed(&relative_label(relative), &error.to_string()),
                    "31",
                    req.color,
                ));
                continue;
            }
        }
        match copy_if_changed(&source, &dest) {
            Ok(CopyResult::Skipped) => {}
            Ok(_) => {
                updated += 1;
                screen.line(&paint(
                    &crate::text::backup_file_updated(&immediate_label(relative)),
                    "32",
                    req.color,
                ));
            }
            Err(error) => {
                copied_ok = false;
                errors += 1;
                screen.line(&paint(
                    &crate::text::backup_file_copy_failed(&relative_label(relative), &error),
                    "31",
                    req.color,
                ));
            }
        }
    }
    let missing = missing_on_source(&entry.dest, &files, &ignore)?;
    let mut gone = 0usize;
    for relative in missing {
        let label = relative_label(&relative);
        if entry.delete_missing {
            let path = entry.dest.join(&relative);
            match fs::remove_file(&path) {
                Ok(()) => {
                    gone += 1;
                    screen.line(&paint(
                        &crate::text::backup_file_missing(&label, true),
                        "93",
                        req.color,
                    ));
                }
                Err(error) => {
                    copied_ok = false;
                    errors += 1;
                    screen.line(&paint(
                        &crate::text::backup_file_copy_failed(&label, &error.to_string()),
                        "31",
                        req.color,
                    ));
                }
            }
        } else {
            gone += 1;
            screen.line(&paint(
                &crate::text::backup_file_missing(&label, false),
                "93",
                req.color,
            ));
        }
    }
    screen.line(&paint(
        &crate::text::backup_totals(checked, updated, gone, entry.delete_missing, errors),
        "94",
        req.color,
    ));
    drop(screen);
    if copied_ok {
        if let Some(saved) = config.backup_mut(repo) {
            saved.last_ok = Some(now_stamp());
        }
        println!("{}", crate::render::paint_info(&crate::text::backup_updated(&repo.display().to_string()), req.color));
    }
    Ok(())
}

fn warn_new_children(
    config: &mut Config,
    parent: &Path,
    children: &[PathBuf],
    parent_dest: &Path,
    req: &Request<'_>,
) -> Result<(), String> {
    let interactive = io::stdout().is_terminal() && io::stdin().is_terminal() && !req.quiet;
    for child in children {
        if config.backup(child).is_some() {
            continue;
        }
        if !config.repos.iter().any(|repo| same_path(repo, child)) {
            continue;
        }
        if req.quiet && !req.force {
            crate::render::begin_body("backup: antes do aviso de filho quiet");
            println!(
                "{}",
                paint_warn(&crate::text::backup_child_quiet(&child.display().to_string()), req.color)
            );
            continue;
        }
        let relative = child.strip_prefix(parent).unwrap_or(child);
        let suggested = parent_dest.join(relative);
        if req.quiet && req.force {
            register_child(config, parent, child, &suggested, false, req.color)?;
            continue;
        }
        if interactive && ask_yes(&crate::text::backup_include_children(), req.color)? {
            register_child(config, parent, child, parent_dest, true, req.color)?;
            if ask_yes(&crate::text::backup_child_run(&child.display().to_string()), req.color)? {
                copy_repo(config, child, req)?;
            }
        }
    }
    Ok(())
}

enum CopyResult {
    Skipped,
    Copied,
    OverwrittenDest,
}

fn copy_if_changed(source: &Path, dest: &Path) -> Result<CopyResult, String> {
    let src_meta = fs::metadata(source).map_err(|e| e.to_string())?;
    if dest.exists() {
        let dst_meta = fs::metadata(dest).map_err(|e| e.to_string())?;
        let same_size = src_meta.len() == dst_meta.len();
        let same_time = src_meta.modified().ok() == dst_meta.modified().ok();
        if same_size && same_time {
            return Ok(CopyResult::Skipped);
        }
        let same_content = files_equal(source, dest)?;
        if same_content {
            return Ok(CopyResult::Skipped);
        }
        let dest_changed = dst_meta.modified().ok() > src_meta.modified().ok();
        fs::copy(source, dest).map_err(|e| e.to_string())?;
        if dest_changed {
            return Ok(CopyResult::OverwrittenDest);
        }
        return Ok(CopyResult::Copied);
    }
    fs::copy(source, dest).map_err(|e| e.to_string())?;
    Ok(CopyResult::Copied)
}

fn files_equal(left: &Path, right: &Path) -> Result<bool, String> {
    let a = fs::read(left).map_err(|e| e.to_string())?;
    let b = fs::read(right).map_err(|e| e.to_string())?;
    Ok(a == b)
}

fn missing_on_source(dest_root: &Path, keep: &[PathBuf], ignore: &Ignore) -> Result<Vec<PathBuf>, String> {
    let existing = eligible_files(dest_root, ignore, &[])?;
    Ok(existing
        .into_iter()
        .filter(|relative| !keep.iter().any(|item| item == relative))
        .collect())
}

fn relative_label(relative: &Path) -> String {
    relative.to_string_lossy().replace('\\', "/")
}

fn immediate_label(relative: &Path) -> String {
    let file = relative
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| relative_label(relative));
    match relative.parent().and_then(|parent| parent.file_name()) {
        Some(folder) => format!("{}/{}", folder.to_string_lossy(), file),
        None => file,
    }
}

struct CopyScreen {
    stop: Arc<AtomicBool>,
    state: Arc<Mutex<CopyScreenState>>,
    handle: Option<JoinHandle<()>>,
}

struct CopyScreenState {
    last_line: Instant,
    dots_open: bool,
}

impl CopyScreen {
    fn start(color: bool) -> Self {
        let _ = color;
        let state = Arc::new(Mutex::new(CopyScreenState {
            last_line: Instant::now(),
            dots_open: false,
        }));
        if !io::stdout().is_terminal() {
            return Self {
                stop: Arc::new(AtomicBool::new(true)),
                state,
                handle: None,
            };
        }
        let stop = Arc::new(AtomicBool::new(false));
        let stop_flag = Arc::clone(&stop);
        let state_flag = Arc::clone(&state);
        let handle = thread::spawn(move || {
            while !stop_flag.load(Ordering::Relaxed) {
                thread::sleep(Duration::from_millis(50));
                if stop_flag.load(Ordering::Relaxed) {
                    break;
                }
                let Ok(mut screen) = state_flag.lock() else {
                    break;
                };
                if screen.last_line.elapsed() < Duration::from_secs(1) {
                    continue;
                }
                if !screen.dots_open {
                    crate::render::blank_mark("backup: copia abre linha dos pontos");
                    screen.dots_open = true;
                }
                print!(".");
                let _ = io::stdout().flush();
                screen.last_line = Instant::now();
            }
        });
        Self {
            stop,
            state,
            handle: Some(handle),
        }
    }

    fn line(&self, text: &str) {
        let Ok(mut screen) = self.state.lock() else {
            println!("{text}");
            return;
        };
        if screen.dots_open {
            crate::render::blank_mark("backup: copia fecha linha dos pontos antes do texto");
            screen.dots_open = false;
        }
        println!("{text}");
        let _ = io::stdout().flush();
        screen.last_line = Instant::now();
    }
}

impl Drop for CopyScreen {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(handle) = self.handle.take() {
            let _ = handle.join();
        }
        if let Ok(mut screen) = self.state.lock() {
            if screen.dots_open {
                crate::render::blank_mark("backup: copia fecha linha dos pontos no fim");
                screen.dots_open = false;
            }
        }
    }
}

pub fn find_children(repo: &Path) -> Vec<PathBuf> {
    let ignore = Ignore::load(repo);
    let mut found = Vec::new();
    let mut pending = vec![repo.to_path_buf()];
    while let Some(dir) = pending.pop() {
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if name == ".git" || name == "node_modules" {
                continue;
            }
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            if kind.is_dir() {
                let relative = path.strip_prefix(repo).unwrap_or(&path);
                let relative_text = relative.to_string_lossy().replace('\\', "/");
                if ignore.excluded(&relative_text, true) {
                    continue;
                }
                if path != repo && is_git_root(&path) {
                    found.push(plain_path(path.canonicalize().unwrap_or(path)));
                    continue;
                }
                pending.push(path);
            }
        }
    }
    found.sort();
    found
}

fn is_git_root(path: &Path) -> bool {
    let git = path.join(".git");
    if git.is_dir() {
        return true;
    }
    if git.is_file() {
        if let Ok(text) = fs::read_to_string(&git) {
            return text.lines().any(|line| {
                let line = line.trim();
                line.starts_with("gitdir:") && line["gitdir:".len()..].trim().len() > 0
            });
        }
    }
    false
}

pub fn eligible_files(repo: &Path, ignore: &Ignore, children: &[PathBuf]) -> Result<Vec<PathBuf>, String> {
    let mut files = Vec::new();
    let mut pending = vec![repo.to_path_buf()];
    while let Some(dir) = pending.pop() {
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let name = entry.file_name();
            let name_str = name.to_string_lossy();
            if name_str == ".git" || name_str == "node_modules" {
                continue;
            }
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            if kind.is_symlink() {
                continue;
            }
            let relative = path.strip_prefix(repo).unwrap_or(&path).to_path_buf();
            let relative_text = relative.to_string_lossy().replace('\\', "/");
            if kind.is_dir() {
                if children.iter().any(|child| same_path(child, &plain_path(path.canonicalize().unwrap_or_else(|_| path.clone())))) {
                    continue;
                }
                if ignore.excluded(&relative_text, true) {
                    continue;
                }
                pending.push(path);
                continue;
            }
            if !kind.is_file() {
                continue;
            }
            if ignore.excluded(&relative_text, false) {
                continue;
            }
            files.push(relative);
        }
    }
    files.sort();
    Ok(files)
}

pub fn state_of(config: &Config, repo: &Path) -> BackupState {
    let Some(entry) = config.backup(repo) else {
        return BackupState::None;
    };
    if entry.paused {
        return BackupState::Paused;
    }
    let Some(last) = entry.last_ok.as_deref() else {
        return BackupState::Outdated;
    };
    match newest_source_stamp(repo) {
        Some(newest) if stamp_after(&newest, last) => BackupState::Outdated,
        Some(_) => BackupState::Current,
        None => BackupState::Current,
    }
}

fn newest_source_stamp(repo: &Path) -> Option<String> {
    let ignore = Ignore::load(repo);
    let children = find_children(repo);
    let files = eligible_files(repo, &ignore, &children).ok()?;
    let mut best: Option<SystemTime> = None;
    for relative in files {
        if relative.file_name().and_then(|name| name.to_str()) == Some(".managed-repo") {
            continue;
        }
        let path = repo.join(relative);
        let Ok(modified) = fs::metadata(&path).and_then(|meta| meta.modified()) else {
            continue;
        };
        if best.is_none_or(|current| modified > current) {
            best = Some(modified);
        }
    }
    best.map(stamp_of)
}

pub fn view_line(config: &Config, repo: &Path) -> String {
    match state_of(config, repo) {
        BackupState::None => crate::text::backup_none().to_string(),
        BackupState::Paused => {
            let dest = config.backup(repo).map(|entry| entry.dest.display().to_string()).unwrap_or_default();
            crate::text::backup_paused_view(&dest)
        }
        BackupState::Outdated => {
            let dest = config.backup(repo).map(|entry| entry.dest.display().to_string()).unwrap_or_default();
            crate::text::backup_outdated_view(&dest)
        }
        BackupState::Current => {
            let dest = config.backup(repo).map(|entry| entry.dest.display().to_string()).unwrap_or_default();
            crate::text::backup_active_view(&dest)
        }
    }
}

fn ensure_bkpignore(repo: &Path, color: bool) -> Result<(), String> {
    let path = repo.join(".bkpignore");
    if path.exists() {
        return Ok(());
    }
    fs::write(&path, DEFAULT_IGNORE).map_err(|e| e.to_string())?;
    crate::render::begin_body("backup: antes do aviso de .bkpignore");
    println!("{}", crate::render::paint_info(crate::text::backup_created_ignore(), color));
    Ok(())
}

fn schedule(on: bool) -> Result<(), String> {
    if !cfg!(windows) {
        return Err(crate::text::backup_schedule_windows().to_string());
    }
    #[cfg(windows)]
    {
        windows_schedule(on)
    }
    #[cfg(not(windows))]
    {
        let _ = on;
        Err(crate::text::backup_schedule_windows().to_string())
    }
}

#[cfg(windows)]
fn windows_schedule(on: bool) -> Result<(), String> {
    const TASK: &str = "repols-backup";
    if !on {
        let output = std::process::Command::new("schtasks")
            .args(["/Delete", "/TN", TASK, "/F"])
            .output()
            .map_err(|e| e.to_string())?;
        if !output.status.success() {
            return Err(schedule_error(&output));
        }
        crate::render::begin_body("backup: antes do aviso de agenda desligada");
        println!("{}", crate::render::paint_info(crate::text::backup_schedule_off(), schedule_color()));
        return Ok(());
    }
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let xml = format!(
        r#"<?xml version="1.0" encoding="UTF-16"?>
<Task version="1.2" xmlns="http://schemas.microsoft.com/windows/2004/02/mit/task">
  <Triggers>
    <SessionStateChangeTrigger>
      <Enabled>true</Enabled>
      <StateChange>SessionLock</StateChange>
    </SessionStateChangeTrigger>
  </Triggers>
  <Principals>
    <Principal id="Author">
      <LogonType>InteractiveToken</LogonType>
      <RunLevel>LeastPrivilege</RunLevel>
    </Principal>
  </Principals>
  <Settings>
    <MultipleInstancesPolicy>IgnoreNew</MultipleInstancesPolicy>
    <DisallowStartIfOnBatteries>false</DisallowStartIfOnBatteries>
    <StopIfGoingOnBatteries>false</StopIfGoingOnBatteries>
    <AllowHardTerminate>true</AllowHardTerminate>
    <StartWhenAvailable>true</StartWhenAvailable>
    <Enabled>true</Enabled>
  </Settings>
  <Actions Context="Author">
    <Exec>
      <Command>{}</Command>
      <Arguments>backup --all --quiet</Arguments>
    </Exec>
  </Actions>
</Task>
"#,
        xml_escape(&exe.display().to_string())
    );
    let dir = std::env::temp_dir();
    let xml_path = dir.join("repols-backup-task.xml");
    let mut encoded = vec![0xFF, 0xFE];
    for unit in xml.encode_utf16() {
        encoded.extend_from_slice(&unit.to_le_bytes());
    }
    fs::write(&xml_path, encoded).map_err(|e| e.to_string())?;
    let output = std::process::Command::new("schtasks")
        .args(["/Create", "/TN", TASK, "/XML", &xml_path.display().to_string(), "/F"])
        .output()
        .map_err(|e| e.to_string())?;
    let _ = fs::remove_file(&xml_path);
    if !output.status.success() {
        return Err(schedule_error(&output));
    }
    crate::render::begin_body("backup: antes do aviso de agenda ligada");
    println!("{}", crate::render::paint_info(crate::text::backup_schedule_on(), schedule_color()));
    Ok(())
}

#[cfg(windows)]
fn schedule_color() -> bool {
    crate::render::color_enabled(
        std::env::var_os("NO_COLOR").is_some(),
        io::stdout().is_terminal(),
    )
}

#[cfg(windows)]
fn schedule_error(output: &std::process::Output) -> String {
    let detail = format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let lower = detail.to_ascii_lowercase();
    if lower.contains("negado") || lower.contains("denied") {
        crate::text::backup_schedule_denied().to_string()
    } else if detail.trim().is_empty() {
        crate::text::backup_schedule_failed().to_string()
    } else {
        format!("{} {}", crate::text::backup_schedule_failed(), detail.trim())
    }
}

#[cfg(windows)]
fn xml_escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

fn ask_yes(question: &str, color: bool) -> Result<bool, String> {
    crate::render::leading_blank("backup: antes da pergunta");
    println!("{}", paint_question(question, color));
    Ok(matches!(menu::ask_yes_no(color)?, YesNo::Yes))
}

fn paint_question(text: &str, color: bool) -> String {
    if !color {
        return text.to_string();
    }
    format!("\u{1b}[97m{text}\u{1b}[0m")
}

fn paint_warn(text: &str, color: bool) -> String {
    crate::render::paint_warn(text, color)
}

fn paint(text: &str, code: &str, color: bool) -> String {
    if !color {
        return text.to_string();
    }
    format!("\u{1b}[{code}m{text}\u{1b}[0m")
}

fn read_line() -> Result<String, String> {
    let mut line = String::new();
    io::stdin()
        .read_line(&mut line)
        .map_err(|e| crate::text::read_answer(&e.to_string()))?;
    Ok(line)
}

fn now_stamp() -> String {
    stamp_of(SystemTime::now())
}

fn stamp_of(time: SystemTime) -> String {
    time.duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs().to_string())
        .unwrap_or_else(|_| "0".to_string())
}

fn stamp_after(left: &str, right: &str) -> bool {
    match (left.parse::<u64>(), right.parse::<u64>()) {
        (Ok(left), Ok(right)) => left > right,
        _ => left > right,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;
    use std::fs;

    fn managed(dir: &Path) {
        fs::write(dir.join(".managed-repo"), "version = \"0.5.0\"\n").unwrap();
    }

    #[test]
    fn copy_skips_git_and_node_modules_and_default_ignore() {
        let root = tempfile::tempdir().unwrap();
        let repo = root.path().join("repo");
        let dest = root.path().join("dest");
        fs::create_dir_all(repo.join(".git")).unwrap();
        fs::create_dir_all(repo.join("node_modules/pkg")).unwrap();
        fs::create_dir_all(repo.join("target")).unwrap();
        fs::create_dir_all(repo.join("src")).unwrap();
        managed(&repo);
        fs::write(repo.join("src/main.rs"), "fn main() {}\n").unwrap();
        fs::write(repo.join("node_modules/pkg/index.js"), "x").unwrap();
        fs::write(repo.join("target/out"), "bin").unwrap();
        fs::write(repo.join(".git/config"), "git").unwrap();
        fs::write(repo.join(".bkpignore"), DEFAULT_IGNORE).unwrap();
        let ignore = Ignore::load(&repo);
        let files = eligible_files(&repo, &ignore, &[]).unwrap();
        let names: Vec<_> = files.iter().map(|p| p.to_string_lossy().replace('\\', "/")).collect();
        assert!(names.iter().any(|n| n == "src/main.rs"));
        assert!(!names.iter().any(|n| n.contains("node_modules")));
        assert!(!names.iter().any(|n| n.contains(".git")));
        assert!(!names.iter().any(|n| n.starts_with("target")));
        let _ = dest;
    }

    #[test]
    fn child_git_dir_and_gitdir_file_are_found() {
        let root = tempfile::tempdir().unwrap();
        let parent = root.path().join("parent");
        let child = parent.join("api");
        let nested = parent.join("tools/cli");
        fs::create_dir_all(child.join(".git")).unwrap();
        fs::create_dir_all(&nested).unwrap();
        fs::create_dir_all(parent.join(".git")).unwrap();
        managed(&parent);
        fs::write(nested.join(".git"), "gitdir: ../.git/modules/cli\n").unwrap();
        let found = find_children(&parent);
        assert!(found.iter().any(|path| path.ends_with("api")));
        assert!(found.iter().any(|path| path.ends_with("cli")));
    }

    #[test]
    fn copy_updates_only_changed_file_and_keeps_missing_when_asked() {
        let root = tempfile::tempdir().unwrap();
        let repo = root.path().join("repo");
        let dest = root.path().join("dest");
        fs::create_dir_all(&repo).unwrap();
        managed(&repo);
        fs::write(repo.join("keep.txt"), "one").unwrap();
        fs::write(repo.join("gone.txt"), "gone").unwrap();
        let config_path = root.path().join("repols.json");
        let mut config = Config::default();
        config.add(repo.clone());
        config.set_backup(
            &repo,
            BackupEntry {
                dest: dest.clone(),
                delete_missing: false,
                paused: false,
                last_ok: None,
            },
        );
        config.save_to(&config_path).unwrap();
        let req = Request {
            target: Some("repo"),
            dest: None,
            all: false,
            unregister: false,
            pause: false,
            resume: false,
            include_children: Some(false),
            delete_missing: None,
            force: false,
            quiet: true,
            schedule: None,
            color: false,
            config_path: &config_path,
        };
        copy_repo(&mut config, &repo, &req).unwrap();
        assert_eq!(fs::read_to_string(dest.join("keep.txt")).unwrap(), "one");
        fs::remove_file(repo.join("gone.txt")).unwrap();
        fs::write(repo.join("keep.txt"), "two").unwrap();
        copy_repo(&mut config, &repo, &req).unwrap();
        assert_eq!(fs::read_to_string(dest.join("keep.txt")).unwrap(), "two");
        assert!(dest.join("gone.txt").exists());
        if let Some(entry) = config.backup_mut(&repo) {
            entry.delete_missing = true;
        }
        copy_repo(&mut config, &repo, &req).unwrap();
        assert!(!dest.join("gone.txt").exists());
    }

    #[test]
    fn pause_and_state_follow_config() {
        let root = tempfile::tempdir().unwrap();
        let repo = root.path().join("repo");
        fs::create_dir_all(&repo).unwrap();
        managed(&repo);
        fs::write(repo.join("a.txt"), "a").unwrap();
        let mut config = Config::default();
        config.add(repo.clone());
        assert_eq!(state_of(&config, &repo), BackupState::None);
        config.set_backup(
            &repo,
            BackupEntry {
                dest: root.path().join("dest"),
                delete_missing: false,
                paused: false,
                last_ok: None,
            },
        );
        assert_eq!(state_of(&config, &repo), BackupState::Outdated);
        config.backup_mut(&repo).unwrap().paused = true;
        assert_eq!(state_of(&config, &repo), BackupState::Paused);
    }

    fn quiet_req<'a>(config_path: &'a Path, dest: Option<&'a str>, all: bool) -> Request<'a> {
        Request {
            target: if all { None } else { Some("repo") },
            dest,
            all,
            unregister: false,
            pause: false,
            resume: false,
            include_children: Some(false),
            delete_missing: Some(false),
            force: false,
            quiet: true,
            schedule: None,
            color: false,
            config_path,
        }
    }

    #[test]
    fn path_saves_dest_without_copying() {
        let root = tempfile::tempdir().unwrap();
        let repo = root.path().join("repo");
        let dest = root.path().join("dest");
        fs::create_dir_all(&repo).unwrap();
        managed(&repo);
        fs::write(repo.join("a.txt"), "a").unwrap();
        let config_path = root.path().join("repols.json");
        let mut config = Config::default();
        config.add(repo.clone());
        config.save_to(&config_path).unwrap();
        let dest_text = dest.to_str().unwrap();
        run(quiet_req(&config_path, Some(dest_text), false)).unwrap();
        let loaded = Config::load_from(&config_path).unwrap();
        assert!(loaded.backup(&repo).is_some());
        assert!(!dest.join("a.txt").exists());
        assert!(repo.join(".bkpignore").is_file());
    }

    #[test]
    fn quiet_does_not_register_a_new_child() {
        let root = tempfile::tempdir().unwrap();
        let parent = root.path().join("repo");
        let child = parent.join("api");
        let dest = root.path().join("dest");
        fs::create_dir_all(child.join(".git")).unwrap();
        fs::create_dir_all(parent.join(".git")).unwrap();
        managed(&parent);
        managed(&child);
        fs::write(parent.join("keep.txt"), "keep").unwrap();
        fs::write(child.join("child.txt"), "child").unwrap();
        let config_path = root.path().join("repols.json");
        let mut config = Config::default();
        config.add(parent.clone());
        config.add(child.clone());
        config.set_backup(
            &parent,
            BackupEntry {
                dest: dest.clone(),
                delete_missing: false,
                paused: false,
                last_ok: None,
            },
        );
        config.save_to(&config_path).unwrap();
        copy_repo(&mut config, &parent, &quiet_req(&config_path, None, false)).unwrap();
        assert!(dest.join("keep.txt").is_file());
        assert!(!dest.join("api").join("child.txt").exists());
        assert!(config.backup(&child).is_none());
    }

    #[test]
    fn pause_keeps_the_repo_out_of_all() {
        let root = tempfile::tempdir().unwrap();
        let repo = root.path().join("repo");
        let dest = root.path().join("dest");
        fs::create_dir_all(&repo).unwrap();
        managed(&repo);
        fs::write(repo.join("a.txt"), "a").unwrap();
        let config_path = root.path().join("repols.json");
        let mut config = Config::default();
        config.add(repo.clone());
        config.set_backup(
            &repo,
            BackupEntry {
                dest: dest.clone(),
                delete_missing: false,
                paused: true,
                last_ok: None,
            },
        );
        config.save_to(&config_path).unwrap();
        run(quiet_req(&config_path, None, true)).unwrap();
        assert!(!dest.join("a.txt").exists());
    }

    #[test]
    fn source_change_marks_backup_outdated() {
        let root = tempfile::tempdir().unwrap();
        let repo = root.path().join("repo");
        let dest = root.path().join("dest");
        fs::create_dir_all(&repo).unwrap();
        managed(&repo);
        fs::write(repo.join("a.txt"), "a").unwrap();
        let config_path = root.path().join("repols.json");
        let mut config = Config::default();
        config.add(repo.clone());
        config.set_backup(
            &repo,
            BackupEntry {
                dest: dest.clone(),
                delete_missing: false,
                paused: false,
                last_ok: None,
            },
        );
        copy_repo(&mut config, &repo, &quiet_req(&config_path, None, false)).unwrap();
        assert_eq!(state_of(&config, &repo), BackupState::Current);
        std::thread::sleep(std::time::Duration::from_secs(2));
        fs::write(repo.join("a.txt"), "changed").unwrap();
        assert_eq!(state_of(&config, &repo), BackupState::Outdated);
    }

    #[test]
    fn dest_only_change_is_overwritten() {
        let root = tempfile::tempdir().unwrap();
        let repo = root.path().join("repo");
        let dest = root.path().join("dest");
        fs::create_dir_all(&repo).unwrap();
        managed(&repo);
        fs::write(repo.join("a.txt"), "source").unwrap();
        let config_path = root.path().join("repols.json");
        let mut config = Config::default();
        config.add(repo.clone());
        config.set_backup(
            &repo,
            BackupEntry {
                dest: dest.clone(),
                delete_missing: false,
                paused: false,
                last_ok: None,
            },
        );
        copy_repo(&mut config, &repo, &quiet_req(&config_path, None, false)).unwrap();
        std::thread::sleep(std::time::Duration::from_secs(2));
        fs::write(dest.join("a.txt"), "dest-edit").unwrap();
        copy_repo(&mut config, &repo, &quiet_req(&config_path, None, false)).unwrap();
        assert_eq!(fs::read_to_string(dest.join("a.txt")).unwrap(), "source");
    }

    #[test]
    fn unregister_keeps_the_destination_folder() {
        let root = tempfile::tempdir().unwrap();
        let repo = root.path().join("repo");
        let dest = root.path().join("dest");
        fs::create_dir_all(&repo).unwrap();
        fs::create_dir_all(&dest).unwrap();
        managed(&repo);
        fs::write(dest.join("kept.txt"), "kept").unwrap();
        let config_path = root.path().join("repols.json");
        let mut config = Config::default();
        config.add(repo.clone());
        config.set_backup(
            &repo,
            BackupEntry {
                dest: dest.clone(),
                delete_missing: false,
                paused: false,
                last_ok: None,
            },
        );
        config.save_to(&config_path).unwrap();
        let mut req = quiet_req(&config_path, None, false);
        req.unregister = true;
        run(req).unwrap();
        let loaded = Config::load_from(&config_path).unwrap();
        assert!(loaded.backup(&repo).is_none());
        assert!(dest.join("kept.txt").is_file());
    }

    #[test]
    fn labels_use_the_immediate_folder_and_the_relative_path() {
        assert_eq!(immediate_label(Path::new("src/main.rs")), "src/main.rs");
        assert_eq!(immediate_label(Path::new("docs/api/readme.md")), "api/readme.md");
        assert_eq!(immediate_label(Path::new("keep.txt")), "keep.txt");
        assert_eq!(relative_label(Path::new("docs/api/readme.md")), "docs/api/readme.md");
    }

    #[test]
    fn missing_source_files_are_listed_and_kept() {
        let root = tempfile::tempdir().unwrap();
        let repo = root.path().join("repo");
        let dest = root.path().join("dest");
        fs::create_dir_all(&repo).unwrap();
        managed(&repo);
        fs::create_dir_all(&dest).unwrap();
        fs::write(repo.join("keep.txt"), "keep").unwrap();
        fs::write(dest.join("keep.txt"), "keep").unwrap();
        fs::write(dest.join("zombie.txt"), "old").unwrap();
        let ignore = Ignore::load(&repo);
        let keep = eligible_files(&repo, &ignore, &[]).unwrap();
        let missing = missing_on_source(&dest, &keep, &ignore).unwrap();
        let names: Vec<_> = missing.iter().map(|path| relative_label(path)).collect();
        assert_eq!(names, vec!["zombie.txt".to_string()]);
    }
}
