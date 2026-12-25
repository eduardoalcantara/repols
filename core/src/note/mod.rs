//! Nota do usuário. Fica no `repols.json`, fora do `.managed-repo`.

use std::io::{self, IsTerminal};
use std::path::Path;

use crate::config::{plain_path, Config};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AfterInput {
    Save(String),
    AskDelete,
    Leave,
}

/// Junta as palavras da linha. Vazio significa que o comando não trouxe texto.
pub fn joined(parts: &[String]) -> String {
    parts.join(" ").trim().to_string()
}

pub fn after_input(typed: &str, had_note: bool) -> AfterInput {
    let text = typed.trim();
    if !text.is_empty() {
        AfterInput::Save(text.to_string())
    } else if had_note {
        AfterInput::AskDelete
    } else {
        AfterInput::Leave
    }
}

pub fn resolve(target: &str, config_path: &Path) -> Result<(Config, std::path::PathBuf), String> {
    let config = Config::load_from(config_path)?;
    let repo = crate::view::resolve(target, &config.repos)?;
    Ok((config, plain_path(repo)))
}

pub fn save_note(config_path: &Path, repo: &Path, text: &str) -> Result<(), String> {
    let mut config = Config::load_from(config_path)?;
    config.set_user_note(repo, text);
    config.save_to(config_path)
}

pub fn delete_note(config_path: &Path, repo: &Path) -> Result<bool, String> {
    let mut config = Config::load_from(config_path)?;
    let had = !config.user_note(repo).is_empty();
    config.clear_user_note(repo);
    config.save_to(config_path)?;
    Ok(had)
}

pub fn run(
    target: &str,
    text: &[String],
    clear: bool,
    quiet: bool,
    color: bool,
    config_path: &Path,
) -> Result<(), String> {
    let note = joined(text);
    if clear && !note.is_empty() {
        return Err(crate::text::note_clear_needs_no_text().to_string());
    }
    let (config, repo) = resolve(target, config_path)?;
    let shown = repo.display().to_string();
    let current = config.user_note(&repo).to_string();
    if clear {
        let had = delete_note(config_path, &repo)?;
        if had {
            crate::render::begin_body("note: antes do aviso de nota apagada");
            println!("{}", crate::text::note_deleted(&shown));
        } else {
            crate::render::begin_body("note: antes do aviso de nota ausente");
            println!("{}", crate::text::note_missing(&shown));
        }
        return Ok(());
    }
    if !note.is_empty() {
        save_note(config_path, &repo, &note)?;
        crate::render::begin_body("note: antes do aviso de nota gravada");
        println!("{}", crate::text::note_saved(&shown));
        return Ok(());
    }
    let ask = io::stdout().is_terminal() && !quiet;
    if !ask {
        if current.is_empty() {
            crate::render::begin_body("note: antes do aviso de nota ausente");
            println!("{}", crate::text::note_missing(&shown));
        } else {
            crate::render::begin_body("note: antes da nota");
            println!("{current}");
        }
        return Ok(());
    }
    crate::render::leading_blank("note: antes da pergunta de texto");
    println!("{}", paint_question(crate::text::note_input(), color));
    let typed = read_line()?;
    match after_input(&typed, !current.is_empty()) {
        AfterInput::Save(text) => {
            save_note(config_path, &repo, &text)?;
            println!("{}", crate::render::paint_info(&crate::text::note_saved(&shown), color));
        }
        AfterInput::AskDelete => {
            crate::render::leading_blank("note: antes da pergunta de apagar");
            println!("{}", paint_question(crate::text::note_delete(), color));
            match crate::menu::ask_yes_no(color)? {
                crate::menu::YesNo::Yes => {
                    delete_note(config_path, &repo)?;
                    println!("{}", crate::text::note_deleted(&shown));
                }
                crate::menu::YesNo::No | crate::menu::YesNo::Stop => {}
            }
        }
        AfterInput::Leave => {}
    }
    Ok(())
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
    use std::fs;

    #[test]
    fn words_become_one_note_and_blank_input_asks_only_when_a_note_exists() {
        assert_eq!(joined(&["hello".into(), "world".into()]), "hello world");
        assert_eq!(joined(&["  ".into()]), "");
        assert_eq!(after_input("  nova  ", false), AfterInput::Save("nova".into()));
        assert_eq!(after_input("\n", true), AfterInput::AskDelete);
        assert_eq!(after_input("", false), AfterInput::Leave);
    }

    #[test]
    fn a_note_is_replaced_and_cleared_in_the_config() {
        let dir = tempfile::tempdir().unwrap();
        let repo = dir.path().join("mayte");
        fs::create_dir(&repo).unwrap();
        let config_path = dir.path().join("repols.json");
        let mut config = Config::default();
        config.add(repo.clone());
        config.save_to(&config_path).unwrap();

        save_note(&config_path, &repo, "primeira").unwrap();
        save_note(&config_path, &repo, "segunda").unwrap();
        let loaded = Config::load_from(&config_path).unwrap();
        assert_eq!(loaded.user_note(&repo), "segunda");

        assert!(delete_note(&config_path, &repo).unwrap());
        assert!(!delete_note(&config_path, &repo).unwrap());
        let loaded = Config::load_from(&config_path).unwrap();
        assert_eq!(loaded.user_note(&repo), "");
    }

    #[test]
    fn clear_with_text_is_an_error() {
        let dir = tempfile::tempdir().unwrap();
        let repo = dir.path().join("mayte");
        fs::create_dir(&repo).unwrap();
        let config_path = dir.path().join("repols.json");
        let mut config = Config::default();
        config.add(repo.clone());
        config.save_to(&config_path).unwrap();
        let error = run("mayte", &["ainda".into()], true, true, false, &config_path).unwrap_err();
        assert_eq!(error, crate::text::note_clear_needs_no_text());
        assert_eq!(Config::load_from(&config_path).unwrap().user_note(&repo), "");
    }
}
