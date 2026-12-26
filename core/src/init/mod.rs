//! `init`: cria o `.managed-repo`, acrescenta a regra e registra o caminho.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use crate::compat;
use crate::config::Config;
use crate::domain::CLI_VERSION;
use crate::git::inspect;
use crate::managed::ManagedFile;

pub fn init_with(path: &Path, config_path: &Path) -> Result<PathBuf, String> {
    init_with_category(path, config_path, "")
}

/// Como [`init_with`], e grava `category` só quando o arquivo ainda não existe.
pub fn init_with_category(path: &Path, config_path: &Path, category: &str) -> Result<PathBuf, String> {
    if !path.is_dir() {
        return Err(crate::text::not_a_folder_label(&path.display().to_string()));
    }
    let path = crate::config::plain_path(path.canonicalize().map_err(|e| format!("path: {e}"))?);
    let marker = path.join(".managed-repo");
    let existing = if marker.is_file() {
        Some(ManagedFile::read(&marker)?)
    } else {
        None
    };
    let stamp = if existing.as_ref().is_none_or(|file| file.data.own_updated_at().is_none())
        && inspect(&path, false).last_commit.is_none()
    {
        let skip = if existing.is_some() {
            compat::existing_rule_files(&path)
        } else {
            Vec::new()
        };
        newest_file_stamp(&path, &skip)
    } else {
        None
    };
    if existing.is_none() {
        ManagedFile::create_with_category(&marker, CLI_VERSION, stamp.as_deref(), category)?;
    } else if let Some(stamp) = stamp.as_deref() {
        ManagedFile::set_updated_at(&marker, stamp)?;
    }
    compat::apply(&path)?;
    let mut config = Config::load_from(config_path)?;
    config.add(path.clone());
    config.save_to(config_path)?;
    Ok(path)
}

const SKIP_DIRS: &[&str] = &[".git", "node_modules", "target"];

fn newest_file_stamp(root: &Path, skip_files: &[PathBuf]) -> Option<String> {
    let mut best: Option<SystemTime> = None;
    let mut pending = vec![root.to_path_buf()];
    while let Some(dir) = pending.pop() {
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            if kind.is_symlink() {
                continue;
            }
            if kind.is_dir() {
                let skip = path
                    .file_name()
                    .and_then(|name| name.to_str())
                    .is_some_and(|name| SKIP_DIRS.contains(&name));
                if !skip {
                    pending.push(path);
                }
                continue;
            }
            if !kind.is_file() {
                continue;
            }
            if path.file_name().and_then(|name| name.to_str()) == Some(".managed-repo") {
                continue;
            }
            if skip_files.iter().any(|skip| skip == &path) {
                continue;
            }
            let Ok(modified) = entry.metadata().and_then(|meta| meta.modified()) else {
                continue;
            };
            if best.is_none_or(|current| modified > current) {
                best = Some(modified);
            }
        }
    }
    best.and_then(format_stamp)
}

/// Data e hora locais no formato da ficha: `YYYY-MM-DD HH:MM`.
pub(crate) fn local_minute(time: SystemTime) -> String {
    let Some(stamp) = format_stamp(time) else {
        return String::new();
    };
    if stamp.len() >= 16 {
        format!("{} {}", &stamp[..10], &stamp[11..16])
    } else {
        stamp
    }
}

fn format_stamp(time: SystemTime) -> Option<String> {
    #[cfg(windows)]
    {
        format_windows_local(time)
    }
    #[cfg(not(windows))]
    {
        format_utc(time)
    }
}

#[cfg(windows)]
fn format_windows_local(time: SystemTime) -> Option<String> {
    let elapsed = time.duration_since(UNIX_EPOCH).ok()?;
    let hundred_ns = elapsed
        .as_secs()
        .checked_mul(10_000_000)?
        .checked_add(u64::from(elapsed.subsec_nanos() / 100))?;
    let ticks = hundred_ns.checked_add(116_444_736_000_000_000)?;
    let utc = FileTime { low: ticks as u32, high: (ticks >> 32) as u32 };
    let mut local = FileTime { low: 0, high: 0 };
    let mut parts = SysTime {
        year: 0,
        month: 0,
        day_of_week: 0,
        day: 0,
        hour: 0,
        minute: 0,
        second: 0,
        millis: 0,
    };
    unsafe {
        if FileTimeToLocalFileTime(&utc, &mut local) == 0 {
            return None;
        }
        if FileTimeToSystemTime(&local, &mut parts) == 0 {
            return None;
        }
    }
    let local_ticks = (u64::from(local.high) << 32) | u64::from(local.low);
    let offset = (local_ticks as i64 - ticks as i64) / 10_000_000;
    let sign = if offset >= 0 { '+' } else { '-' };
    let abs = offset.abs();
    Some(format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}{sign}{:02}:{:02}",
        parts.year,
        parts.month,
        parts.day,
        parts.hour,
        parts.minute,
        parts.second,
        abs / 3600,
        (abs % 3600) / 60
    ))
}

#[cfg(windows)]
#[repr(C)]
struct FileTime {
    low: u32,
    high: u32,
}

#[cfg(windows)]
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

#[cfg(windows)]
unsafe extern "system" {
    fn FileTimeToLocalFileTime(utc: *const FileTime, local: *mut FileTime) -> i32;
    fn FileTimeToSystemTime(file: *const FileTime, system: *mut SysTime) -> i32;
}

#[cfg(not(windows))]
fn format_utc(time: SystemTime) -> Option<String> {
    let unix = time.duration_since(UNIX_EPOCH).ok()?.as_secs() as i64;
    let days = unix.div_euclid(86400);
    let secs = unix.rem_euclid(86400);
    let (year, month, day) = civil_from_days(days);
    Some(format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        secs / 3600,
        (secs % 3600) / 60,
        secs % 60
    ))
}

#[cfg(not(windows))]
fn civil_from_days(mut z: i64) -> (i32, u32, u32) {
    z += 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = (z - era * 146097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (y as i32 + i32::from(m <= 2), m as u32, d as u32)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn init_is_idempotent_and_keeps_existing_rules() {
        let dir = tempfile::tempdir().unwrap();
        let repo = dir.path().join("repo");
        fs::create_dir_all(repo.join(".cursor/rules")).unwrap();
        fs::write(repo.join("AGENTS.md"), "regra antiga\n").unwrap();
        fs::write(repo.join(".cursor/rules/existente.mdc"), "nao mexer\n").unwrap();
        let config = dir.path().join("repols.json");

        let first = init_with(&repo, &config).unwrap();
        let second = init_with(&repo, &config).unwrap();
        assert_eq!(first, second);

        let agents = fs::read_to_string(repo.join("AGENTS.md")).unwrap();
        assert!(agents.starts_with("regra antiga\n"));
        assert_eq!(agents.matches(".managed-repo").count(), 1);
        assert_eq!(
            fs::read_to_string(repo.join(".cursor/rules/existente.mdc")).unwrap(),
            "nao mexer\n"
        );
        assert!(repo.join(".cursor/rules/repols.mdc").is_file());

        let managed = ManagedFile::read(&repo.join(".managed-repo")).unwrap();
        assert_eq!(managed.version, CLI_VERSION);
        assert!(managed.data.own_updated_at().is_some());

        let loaded = Config::load_from(&config).unwrap();
        assert_eq!(loaded.repos, vec![first]);
        assert!(managed.data.category().is_empty());
    }

    #[test]
    fn init_writes_category_only_when_the_file_is_new() {
        let dir = tempfile::tempdir().unwrap();
        let repo = dir.path().join("repo");
        fs::create_dir(&repo).unwrap();
        let config = dir.path().join("repols.json");
        init_with_category(&repo, &config, "software").unwrap();
        let managed = ManagedFile::read(&repo.join(".managed-repo")).unwrap();
        assert_eq!(managed.data.category(), "software");
        init_with_category(&repo, &config, "devices").unwrap();
        let again = ManagedFile::read(&repo.join(".managed-repo")).unwrap();
        assert_eq!(again.data.category(), "software");
    }

    #[test]
    fn init_creates_agents_when_the_repo_has_none() {
        let dir = tempfile::tempdir().unwrap();
        let repo = dir.path().join("vazio");
        fs::create_dir(&repo).unwrap();
        let config = dir.path().join("repols.json");
        init_with(&repo, &config).unwrap();
        let agents = fs::read_to_string(repo.join("AGENTS.md")).unwrap();
        assert!(agents.contains(".managed-repo"));
        assert!(repo.join(".managed-repo").is_file());
        let managed = ManagedFile::read(&repo.join(".managed-repo")).unwrap();
        assert!(managed.data.own_updated_at().is_none());
    }

    #[test]
    fn newest_file_is_stored_and_our_files_are_skipped_on_a_second_pass() {
        let dir = tempfile::tempdir().unwrap();
        let repo = dir.path().join("teams-rec");
        fs::create_dir_all(repo.join(".git")).unwrap();
        fs::write(repo.join("note.txt"), "old").unwrap();
        fs::write(repo.join(".git").join("config"), "git").unwrap();
        touch(&repo.join("note.txt"), 1_700_000_000);
        touch(&repo.join(".git").join("config"), 1_800_000_000);
        let config = dir.path().join("repols.json");

        init_with(&repo, &config).unwrap();
        let stored = ManagedFile::read(&repo.join(".managed-repo")).unwrap();
        let stamp = stored.data.own_updated_at().expect("data gravada");
        assert!(stamp.starts_with("2023"), "{stamp}");

        touch(&repo.join("AGENTS.md"), 1_800_000_000);
        touch(&repo.join(".managed-repo"), 1_800_000_000);
        init_with(&repo, &config).unwrap();
        let again = ManagedFile::read(&repo.join(".managed-repo")).unwrap();
        assert_eq!(again.data.updated_at, stored.data.updated_at);
    }

    #[test]
    fn an_existing_empty_file_takes_the_project_file_not_the_agent_file() {
        let dir = tempfile::tempdir().unwrap();
        let repo = dir.path().join("teams-rec");
        fs::create_dir(&repo).unwrap();
        fs::write(repo.join("note.txt"), "old").unwrap();
        fs::write(repo.join("AGENTS.md"), "regra\n").unwrap();
        ManagedFile::create(&repo.join(".managed-repo"), CLI_VERSION).unwrap();
        touch(&repo.join("note.txt"), 1_700_000_000);
        touch(&repo.join("AGENTS.md"), 1_800_000_000);
        touch(&repo.join(".managed-repo"), 1_800_000_000);
        let config = dir.path().join("repols.json");

        init_with(&repo, &config).unwrap();
        let stored = ManagedFile::read(&repo.join(".managed-repo")).unwrap();
        let stamp = stored.data.own_updated_at().expect("data gravada");
        assert!(stamp.starts_with("2023"), "{stamp}");
    }

    #[test]
    fn a_commit_keeps_updated_at_empty() {
        let dir = tempfile::tempdir().unwrap();
        let repo = dir.path().join("com-commit");
        fs::create_dir(&repo).unwrap();
        let output = std::process::Command::new("git")
            .arg("-C")
            .arg(&repo)
            .args(["init", "-b", "main"])
            .output()
            .unwrap();
        assert!(output.status.success());
        fs::write(repo.join("readme.md"), "a").unwrap();
        assert!(std::process::Command::new("git")
            .arg("-C")
            .arg(&repo)
            .args(["add", "readme.md"])
            .status()
            .unwrap()
            .success());
        let commit = std::process::Command::new("git")
            .arg("-C")
            .arg(&repo)
            .args(["-c", "user.email=repols@example.com", "-c", "user.name=repols", "-c", "commit.gpgsign=false", "commit", "-m", "init"])
            .output()
            .unwrap();
        assert!(commit.status.success(), "{}", String::from_utf8_lossy(&commit.stderr));
        let config = dir.path().join("repols.json");

        init_with(&repo, &config).unwrap();
        let stored = ManagedFile::read(&repo.join(".managed-repo")).unwrap();
        assert!(stored.data.own_updated_at().is_none());
    }

    fn touch(path: &Path, secs: u64) {
        let file = fs::OpenOptions::new().write(true).open(path).unwrap();
        file.set_modified(UNIX_EPOCH + std::time::Duration::from_secs(secs)).unwrap();
    }
}
