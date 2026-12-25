//! Arquivo de repositório gerenciado. A pasta não tem caminho fixo.

use std::fs;
use std::io::{self, IsTerminal, Write};
use std::path::{Path, PathBuf};

use crate::config::{plain_path, Config};
use crate::menu::{self, YesNo};

pub struct Request<'a> {
    pub target: Option<&'a str>,
    pub path: Option<&'a str>,
    pub path_flag: bool,
    pub unarchive: bool,
    pub force: bool,
    pub quiet: bool,
    pub color: bool,
    pub config_path: &'a Path,
}

pub fn run(req: Request<'_>) -> Result<(), String> {
    if req.unarchive && req.path_flag {
        return Err(crate::text::archive_unarchive_path().to_string());
    }
    let mut config = Config::load_from(req.config_path)?;
    if req.path_flag && req.target.is_none() {
        return set_path(&mut config, &req);
    }
    let Some(target) = req.target else {
        return Ok(());
    };
    let repo = crate::view::resolve(target, &config.repos)?;
    let repo = plain_path(repo);
    if req.unarchive {
        return restore(&mut config, &repo, &req);
    }
    archive_repo(&mut config, &repo, &req)
}

pub fn archived_count(config: &Config) -> usize {
    config.archived_repos().len()
}

fn set_path(config: &mut Config, req: &Request<'_>) -> Result<(), String> {
    let folder = match req.path.map(str::trim).filter(|text| !text.is_empty()) {
        Some(path) => PathBuf::from(path),
        None => {
            let interactive = io::stdout().is_terminal() && io::stdin().is_terminal() && !req.quiet;
            if !interactive {
                return Err(crate::text::archive_path_missing().to_string());
            }
            ask_path()?
        }
    };
    fs::create_dir_all(&folder).map_err(|e| crate::text::archive_path_failed(&folder.display().to_string(), &e.to_string()))?;
    config.archive_path = Some(plain_path(folder));
    config.save_to(req.config_path)?;
    crate::render::begin_body("archive: antes do caminho gravado");
    println!("{}", crate::text::archive_path_saved());
    Ok(())
}

fn archive_repo(config: &mut Config, repo: &Path, req: &Request<'_>) -> Result<(), String> {
    let shown = repo.display().to_string();
    if config.is_archived(repo) {
        return Err(crate::text::archive_already(&shown));
    }
    if config.archive_path.is_none() {
        if req.path_flag {
            set_path(config, req)?;
            *config = Config::load_from(req.config_path)?;
        } else {
            let interactive = io::stdout().is_terminal() && io::stdin().is_terminal() && !req.quiet;
            if !interactive {
                return Err(crate::text::archive_path_missing().to_string());
            }
            let folder = ask_path()?;
            fs::create_dir_all(&folder).map_err(|e| crate::text::archive_path_failed(&folder.display().to_string(), &e.to_string()))?;
            config.archive_path = Some(plain_path(folder));
            config.save_to(req.config_path)?;
            crate::render::begin_body("archive: antes do caminho gravado");
            println!("{}", crate::text::archive_path_saved());
        }
    }
    let interactive = io::stdout().is_terminal() && io::stdin().is_terminal() && !req.quiet;
    if req.quiet && !req.force {
        return Err(crate::text::archive_quiet_force().to_string());
    }
    if !req.force {
        if !interactive {
            return Err(crate::text::archive_quiet_force().to_string());
        }
        if !ask_yes(&crate::text::archive_confirm(&shown), req.color)? {
            return Ok(());
        }
    }
    let archive_root = config
        .archive_path
        .clone()
        .ok_or_else(|| crate::text::archive_path_missing().to_string())?;
    fs::create_dir_all(&archive_root)
        .map_err(|e| crate::text::archive_path_failed(&archive_root.display().to_string(), &e.to_string()))?;
    let name = repo.file_name().ok_or_else(|| crate::text::archive_move_failed(&shown, "name"))?;
    let dest = archive_root.join(name);
    if dest.exists() {
        return Err(crate::text::archive_origin_busy(&dest.display().to_string()));
    }
    move_tree(repo, &dest)?;
    config.relocate(repo, &dest);
    config.set_archived(&dest, repo);
    config.save_to(req.config_path)?;
    crate::render::begin_body("archive: antes do aviso de arquivado");
    println!("{}", crate::text::archive_done(&shown));
    Ok(())
}

fn restore(config: &mut Config, repo: &Path, req: &Request<'_>) -> Result<(), String> {
    let shown = repo.display().to_string();
    let Some(origin) = config.archive_origin(repo).cloned() else {
        return Err(crate::text::archive_not_archived(&shown));
    };
    if req.quiet && !req.force {
        return Err(crate::text::archive_quiet_force().to_string());
    }
    let interactive = io::stdout().is_terminal() && io::stdin().is_terminal() && !req.quiet;
    if !req.force {
        if !interactive {
            return Err(crate::text::archive_quiet_force().to_string());
        }
        if !ask_yes(&crate::text::archive_restore_confirm(&shown), req.color)? {
            return Ok(());
        }
    }
    if origin.exists() {
        return Err(crate::text::archive_origin_busy(&origin.display().to_string()));
    }
    if let Some(parent) = origin.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    move_tree(repo, &origin)?;
    config.relocate(repo, &origin);
    config.clear_archive(&origin);
    config.save_to(req.config_path)?;
    crate::render::begin_body("archive: antes do aviso de restaurado");
    println!("{}", crate::text::archive_restored(&shown));
    Ok(())
}

fn move_tree(from: &Path, to: &Path) -> Result<(), String> {
    match fs::rename(from, to) {
        Ok(()) => Ok(()),
        Err(_) => {
            copy_tree(from, to)?;
            fs::remove_dir_all(from).map_err(|e| crate::text::archive_move_failed(&from.display().to_string(), &e.to_string()))?;
            Ok(())
        }
    }
}

fn copy_tree(from: &Path, to: &Path) -> Result<(), String> {
    fs::create_dir_all(to).map_err(|e| crate::text::archive_move_failed(&to.display().to_string(), &e.to_string()))?;
    for entry in fs::read_dir(from).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let dest = to.join(entry.file_name());
        let kind = entry.file_type().map_err(|e| e.to_string())?;
        if kind.is_dir() {
            copy_tree(&entry.path(), &dest)?;
        } else {
            fs::copy(entry.path(), dest).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

fn ask_path() -> Result<PathBuf, String> {
    crate::render::leading_blank("archive: antes do caminho");
    print!("{}", crate::text::archive_path_prompt());
    let _ = io::stdout().flush();
    let typed = read_line()?;
    let typed = typed.trim();
    if typed.is_empty() {
        return Err(crate::text::archive_path_missing().to_string());
    }
    Ok(PathBuf::from(typed))
}

fn ask_yes(question: &str, color: bool) -> Result<bool, String> {
    crate::render::leading_blank("archive: antes da pergunta");
    println!("{}", paint_question(question, color));
    Ok(matches!(menu::ask_yes_no(color)?, YesNo::Yes))
}

fn paint_question(text: &str, color: bool) -> String {
    if !color {
        return text.to_string();
    }
    format!("\u{1b}[97m{text}\u{1b}[0m")
}

fn read_line() -> Result<String, String> {
    let mut line = String::new();
    io::stdin()
        .read_line(&mut line)
        .map_err(|e| crate::text::read_answer(&e.to_string()))?;
    Ok(line)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;
    use std::fs;

    fn managed(dir: &Path) {
        fs::write(dir.join(".managed-repo"), "version = \"0.5.0\"\n").unwrap();
    }

    fn req<'a>(config_path: &'a Path, target: Option<&'a str>, path: Option<&'a str>, path_flag: bool, unarchive: bool, force: bool) -> Request<'a> {
        Request {
            target,
            path,
            path_flag,
            unarchive,
            force,
            quiet: true,
            color: false,
            config_path,
        }
    }

    #[test]
    fn path_is_saved_and_archive_moves_the_repo() {
        let root = tempfile::tempdir().unwrap();
        let repo = root.path().join("repo");
        let archive = root.path().join("archive");
        fs::create_dir_all(&repo).unwrap();
        managed(&repo);
        fs::write(repo.join("keep.txt"), "keep").unwrap();
        let config_path = root.path().join("repols.json");
        let mut config = Config::default();
        config.add(repo.clone());
        config.save_to(&config_path).unwrap();
        let archive_text = archive.to_str().unwrap();
        run(req(&config_path, None, Some(archive_text), true, false, false)).unwrap();
        run(req(&config_path, Some("repo"), None, false, false, true)).unwrap();
        let loaded = Config::load_from(&config_path).unwrap();
        assert!(!repo.exists());
        assert!(archive.join("repo").join("keep.txt").is_file());
        assert_eq!(loaded.live_repos().len(), 0);
        assert_eq!(loaded.archived_repos().len(), 1);
        assert_eq!(archived_count(&loaded), 1);
    }

    #[test]
    fn quiet_without_force_does_not_move() {
        let root = tempfile::tempdir().unwrap();
        let repo = root.path().join("repo");
        let archive = root.path().join("archive");
        fs::create_dir_all(&repo).unwrap();
        managed(&repo);
        let config_path = root.path().join("repols.json");
        let mut config = Config::default();
        config.add(repo.clone());
        config.archive_path = Some(archive);
        config.save_to(&config_path).unwrap();
        let err = run(req(&config_path, Some("repo"), None, false, false, false)).unwrap_err();
        assert!(err.contains("--force") || err.contains("--quiet"));
        assert!(repo.exists());
    }

    #[test]
    fn unarchive_restores_the_origin_and_stops_when_busy() {
        let root = tempfile::tempdir().unwrap();
        let repo = root.path().join("repo");
        let archive = root.path().join("archive");
        fs::create_dir_all(&repo).unwrap();
        managed(&repo);
        fs::write(repo.join("keep.txt"), "keep").unwrap();
        let config_path = root.path().join("repols.json");
        let mut config = Config::default();
        config.add(repo.clone());
        config.archive_path = Some(archive.clone());
        config.save_to(&config_path).unwrap();
        run(req(&config_path, Some("repo"), None, false, false, true)).unwrap();
        let archived = archive.join("repo");
        run(req(&config_path, Some(archived.to_str().unwrap()), None, false, true, true)).unwrap();
        assert!(repo.join("keep.txt").is_file());
        run(req(&config_path, Some("repo"), None, false, false, true)).unwrap();
        fs::create_dir_all(&repo).unwrap();
        let err = run(req(&config_path, Some(archive.join("repo").to_str().unwrap()), None, false, true, true)).unwrap_err();
        assert!(err.contains("already exists") || err.contains("já existe"));
        assert!(archive.join("repo").is_dir());
    }

    #[test]
    fn quiet_without_path_stops() {
        let root = tempfile::tempdir().unwrap();
        let repo = root.path().join("repo");
        fs::create_dir_all(&repo).unwrap();
        managed(&repo);
        let config_path = root.path().join("repols.json");
        let mut config = Config::default();
        config.add(repo.clone());
        config.save_to(&config_path).unwrap();
        let err = run(req(&config_path, Some("repo"), None, false, false, true)).unwrap_err();
        assert!(err.contains("--path"));
        assert!(repo.exists());
    }
}
