//! Categorias registradas no `repols.json`.

use std::fs;
use std::path::{Path, PathBuf};

use crate::config::{plain_path, Config};

pub fn run(add: Option<(&str, &str)>, name: Option<&str>, path: Option<&str>, config_path: &Path) -> Result<(), String> {
    if let Some((cat, folder)) = add {
        return self::add(cat, folder, config_path);
    }
    match (name, path) {
        (None, None) => list(config_path),
        (Some(cat), Some(folder)) => set_path(cat, folder, config_path),
        (Some(_), None) | (None, Some(_)) => Err(crate::text::category_path_usage().to_string()),
    }
}

pub fn add(name: &str, path: &str, config_path: &Path) -> Result<(), String> {
    let name = require_name(name)?;
    let folder = require_folder(path)?;
    let mut config = Config::load_from(config_path)?;
    if config.has_category(name) {
        return Err(crate::text::category_exists(name));
    }
    config.categories.insert(name.to_string(), folder.clone());
    config.save_to(config_path)?;
    crate::render::leading_blank();
    println!("{}", crate::text::category_added(name, &folder.display().to_string()));
    Ok(())
}

pub fn set_path(name: &str, path: &str, config_path: &Path) -> Result<(), String> {
    let name = require_name(name)?;
    let folder = require_folder(path)?;
    let mut config = Config::load_from(config_path)?;
    if !config.has_category(name) {
        return Err(crate::text::category_unknown(name));
    }
    config.categories.insert(name.to_string(), folder.clone());
    config.save_to(config_path)?;
    crate::render::leading_blank();
    println!("{}", crate::text::category_path_saved(name, &folder.display().to_string()));
    Ok(())
}

pub fn list(config_path: &Path) -> Result<(), String> {
    let config = Config::load_from(config_path)?;
    crate::render::begin_body();
    if config.categories.is_empty() {
        println!("{}", crate::text::category_none());
        return Ok(());
    }
    for (name, path) in &config.categories {
        println!("{name}  {}", path.display());
    }
    Ok(())
}

pub fn require_registered(name: &str, config: &Config) -> Result<(), String> {
    if config.has_category(name) {
        Ok(())
    } else {
        Err(crate::text::category_unknown(name))
    }
}

fn require_name(name: &str) -> Result<&str, String> {
    let name = name.trim();
    if name.is_empty() || name == "add" {
        Err(crate::text::category_name_required().to_string())
    } else {
        Ok(name)
    }
}

fn require_folder(path: &str) -> Result<PathBuf, String> {
    let path = PathBuf::from(path);
    if !path.is_dir() {
        return Err(crate::text::category_folder_missing(&path.display().to_string()));
    }
    let folder = plain_path(fs::canonicalize(&path).map_err(|error| error.to_string())?);
    Ok(folder)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn add_lists_and_changes_the_folder() {
        let dir = tempfile::tempdir().unwrap();
        let config = dir.path().join("repols.json");
        Config::default().save_to(&config).unwrap();
        let software = dir.path().join("software");
        let other = dir.path().join("other");
        fs::create_dir(&software).unwrap();
        fs::create_dir(&other).unwrap();

        add("software", &software.display().to_string(), &config).unwrap();
        let loaded = Config::load_from(&config).unwrap();
        assert!(loaded.has_category("software"));
        assert_eq!(loaded.category_names(), vec!["software".to_string()]);

        let again = add("software", &other.display().to_string(), &config).unwrap_err();
        assert!(again.contains("repols category software --path"));

        set_path("software", &other.display().to_string(), &config).unwrap();
        let moved = Config::load_from(&config).unwrap();
        assert_eq!(
            moved.categories.get("software").map(|path| path.file_name().unwrap().to_string_lossy().into_owned()),
            Some("other".to_string())
        );
    }

    #[test]
    fn missing_folder_and_unknown_name_stop() {
        let dir = tempfile::tempdir().unwrap();
        let config = dir.path().join("repols.json");
        Config::default().save_to(&config).unwrap();
        let missing = dir.path().join("gone");
        let err = add("software", &missing.display().to_string(), &config).unwrap_err();
        assert!(err.contains("gone") || err.contains(&missing.display().to_string()));
        let unknown = set_path("software", dir.path().display().to_string().as_str(), &config).unwrap_err();
        assert!(unknown.contains("software"));
    }
}
