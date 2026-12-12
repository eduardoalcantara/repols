//! CLI. Sem parâmetros, mostra a ajuda e sai 0.

use std::io::{self, IsTerminal};

use clap::{CommandFactory, Parser, Subcommand};

use crate::collect::{self, load_all};
use crate::config::Config;
use crate::domain::CLI_VERSION;
use crate::init::init_with;
use crate::managed::{self, COMPAT_RULES};
use crate::render::{self, Layout};
use crate::menu::{self, MenuChoice, MissingChoice, RemoveChoice, UpdateChoice};
use crate::remove::{self, Mode};
use crate::scan::{self, Choice};
use crate::update;

#[derive(Debug, Parser)]
#[command(
    name = "repols",
    version,
    about = "Global view of local AI-assisted git repositories",
    disable_help_subcommand = true
)]
pub struct Cli {
    /// Prints without color. The bars show their width with |.
    #[arg(long, global = true)]
    pub no_color: bool,
    #[command(subcommand)]
    pub command: Option<Command>,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Lists the managed repositories.
    List {
        /// Fetches the remote before counting ahead and behind.
        #[arg(long)]
        fetch: bool,
        /// Order: updated, name, status. Several fields separated by a comma.
        #[arg(long, value_name = "FIELDS", default_value = "updated")]
        sort: String,
    },
    /// Creates .managed-repo and registers the repository.
    Init {
        path: String,
    },
    /// Searches for git repositories and offers to manage the ones outside.
    Scan {
        path: Option<String>,
        /// Does not ask. Without --force, stops without managing.
        #[arg(long)]
        quiet: bool,
        /// With --quiet, manages every repository that is outside.
        #[arg(long)]
        force: bool,
    },
    /// Updates .managed-repo rules when the file version is older.
    Update {
        path: Option<String>,
        /// Updates every repository in the config.
        #[arg(long)]
        all: bool,
        /// Does not ask. Requires --force to write.
        #[arg(long)]
        quiet: bool,
        /// Writes without confirmation.
        #[arg(long)]
        force: bool,
    },
    /// Removes repositories from management.
    Remove,
}

/// Linha em branco do fim, quando a saída não é um terminal.
/// No terminal a última linha da tela já está fechada, e esta quebra extra aparece como a segunda linha em branco.
pub fn trailing_blank() {
    if !io::stdout().is_terminal() {
        println!();
    }
}

pub fn run() -> Result<(), String> {
    let cli = match Cli::try_parse() {
        Ok(cli) => cli,
        Err(err) => {
            render::print_opening(false);
            err.print().map_err(|e| format!("write message: {e}"))?;
            trailing_blank();
            std::process::exit(err.exit_code());
        }
    };
    render::print_opening(cli.no_color);
    let color = use_color(cli.no_color);
    match cli.command {
        None => {
            let mut cmd = Cli::command();
            let help = cmd.render_help();
            print!("{help}");
            Ok(())
        }
        Some(Command::List { fetch, sort }) => {
            let (mut repos, missing, outdated) = {
                let _dots = render::Dots::start();
                let config = Config::load()?;
                let missing = config.missing();
                let outdated = outdated_repos(&config.repos);
                let present: Vec<_> = config.repos.iter().filter(|path| path.is_dir()).cloned().collect();
                let mut repos = load_all(&present, fetch);
                repos.extend(missing.iter().map(|path| collect::not_found(path)));
                (repos, missing, outdated)
            };
            render::sort_repos(&mut repos, &sort);
            let layout = Layout {
                width: render::terminal_width(),
                color,
                show_drive: cfg!(windows),
            };
            print!("{}", render::render_marked(&repos, layout, &update_paths(&outdated)));
            if review_missing(&missing, color)? {
                review_updates(&outdated, color)?;
            }
            Ok(())
        }
        Some(Command::Init { path }) => {
            let registered = init_with(std::path::Path::new(&path), &Config::path())?;
            println!("OK   {}", registered.display());
            Ok(())
        }
        Some(Command::Scan { path, quiet, force }) => run_scan(path, quiet, force, color),
        Some(Command::Update { path, all, quiet, force }) => run_update(path, all, quiet, force),
        Some(Command::Remove) => run_remove(color),
    }
}

fn use_color(no_color: bool) -> bool {
    render::color_enabled(no_color || std::env::var_os("NO_COLOR").is_some(), io::stdout().is_terminal())
}

fn run_scan(path: Option<String>, quiet: bool, force: bool, color: bool) -> Result<(), String> {
    let (found, missing, outdated) = {
        let _dots = render::Dots::start();
        let found = if let Some(path) = path {
            scan::discover(std::path::Path::new(&path))?
        } else {
            scan::discover_all_drives()
        };
        let config = Config::load()?;
        let missing = config.missing();
        let outdated = outdated_repos(&config.repos);
        (found, missing, outdated)
    };
    println!("Managed: {}", found.managed.len());
    let updates = update_paths(&outdated);
    for repo in &found.managed {
        let shown = if render::name_needs_update(repo, &updates) {
            render::mark_repo_name(repo, color)
        } else {
            repo.display().to_string()
        };
        println!("  {shown}");
    }
    println!("Not Managed: {}", found.outsiders.len());
    let choice = if let Some(choice) = scan::resolve_choice(quiet, force) {
        choice
    } else {
        let choice = ask_scan(&found, color)?;
        if !matches!(choice, Choice::Stop) {
            println!();
        }
        choice
    };
    let mut failed = false;
    scan::execute(&found, choice, &Config::path(), |path, error| {
        print_outcome(path, error, color);
        if error.is_some() {
            failed = true;
        }
    })?;
    if review_missing(&missing, color)? {
        review_updates(&outdated, color)?;
    }
    if failed {
        trailing_blank();
        std::process::exit(1);
    }
    Ok(())
}

fn review_missing(missing: &[std::path::PathBuf], color: bool) -> Result<bool, String> {
    if missing.is_empty() {
        return Ok(true);
    }
    if !io::stdout().is_terminal() {
        for path in missing {
            println!("{}", missing_prompt(path));
        }
        return Ok(true);
    }
    println!();
    for (index, path) in missing.iter().enumerate() {
        if index > 0 {
            println!();
        }
        println!("{}", paint_outcome(&missing_prompt(path), false, color));
        println!();
        match menu::ask_missing(color)? {
            MissingChoice::Exit => return Ok(false),
            MissingChoice::Maintain => {}
            MissingChoice::Remove => {
                println!();
                let error = drop_registered(path).err();
                for line in remove::lines(path, Mode::ListOnly, error.as_deref()) {
                    println!("{}", paint_outcome(&line, error.is_none(), color));
                }
            }
        }
    }
    Ok(true)
}

fn review_updates(outdated: &[Outdated], color: bool) -> Result<(), String> {
    if outdated.is_empty() {
        return Ok(());
    }
    if !io::stdout().is_terminal() {
        for item in outdated {
            println!("{}", update_prompt(&item.path, &item.from, CLI_VERSION));
        }
        return Ok(());
    }
    println!();
    for (index, item) in outdated.iter().enumerate() {
        if index > 0 {
            println!();
        }
        println!("{}", paint_update(&update_prompt(&item.path, &item.from, CLI_VERSION), color));
        println!();
        match menu::ask_update(color)? {
            UpdateChoice::Exit => return Ok(()),
            UpdateChoice::Skip => {}
            UpdateChoice::Update => {
                println!();
                let marker = item.path.join(".managed-repo");
                match managed::ManagedFile::replace_rules(&marker, CLI_VERSION) {
                    Ok(_) => {
                        let line = format!("{} is updated.", item.path.display());
                        println!("{}", paint_outcome(&line, true, color));
                    }
                    Err(error) => {
                        let line = format!("{} could not be updated because:", item.path.display());
                        println!("{}", paint_outcome(&line, false, color));
                        println!("{}", paint_outcome(&format!("[{error}]"), false, color));
                    }
                }
            }
        }
    }
    Ok(())
}

struct Outdated {
    path: std::path::PathBuf,
    from: String,
}

fn outdated_repos(repos: &[std::path::PathBuf]) -> Vec<Outdated> {
    repos
        .iter()
        .filter_map(|path| {
            if !path.is_dir() {
                return None;
            }
            let file = managed::ManagedFile::read(&path.join(".managed-repo")).ok()?;
            if !managed::needs_update(&file, CLI_VERSION) {
                return None;
            }
            Some(Outdated {
                path: path.clone(),
                from: file.version,
            })
        })
        .collect()
}

fn missing_prompt(path: &std::path::Path) -> String {
    format!("{} was not found. Do you want to: ", path.display())
}

fn update_prompt(path: &std::path::Path, from: &str, to: &str) -> String {
    format!(
        "{} needs an update from {from} to {to}. Do you want to: ",
        path.display()
    )
}

fn update_paths(outdated: &[Outdated]) -> Vec<std::path::PathBuf> {
    outdated.iter().map(|item| item.path.clone()).collect()
}

fn drop_registered(path: &std::path::Path) -> Result<(), String> {
    let mut config = Config::load()?;
    if !config.remove(path) {
        return Err("not in the list".to_string());
    }
    config.save()
}

fn print_outcome(path: &std::path::Path, error: Option<&str>, color: bool) {
    let success = error.is_none();
    for line in outcome_lines(path, error) {
        println!("{}", paint_outcome(&line, success, color));
    }
}

fn outcome_lines(path: &std::path::Path, error: Option<&str>) -> Vec<String> {
    let text = path.display().to_string();
    if let Some(error) = error {
        vec![
            format!("{text} could not be managed because:"),
            format!("[{error}]"),
        ]
    } else {
        vec![format!("{text} is now managed by me.")]
    }
}

fn paint_outcome(text: &str, success: bool, color: bool) -> String {
    if !color {
        return text.to_string();
    }
    let code = if success { "\u{1b}[32m" } else { "\u{1b}[31m" };
    format!("{code}{text}\u{1b}[0m")
}

fn paint_update(text: &str, color: bool) -> String {
    if !color {
        return text.to_string();
    }
    format!("\u{1b}[93m{text}\u{1b}[0m")
}

fn run_remove(color: bool) -> Result<(), String> {
    let config = Config::load()?;
    if config.repos.is_empty() {
        println!("No managed repositories.");
        return Ok(());
    }
    let (mode, picks) = match menu::ask_remove(&config.repos, color)? {
        RemoveChoice::Cancel => return Ok(()),
        RemoveChoice::ListOnly(picks) => (Mode::ListOnly, picks),
        RemoveChoice::ListAndFolder(picks) => (Mode::ListAndFolder, picks),
    };
    println!();
    let mut failed = false;
    remove::execute(&config.repos, &picks, mode, &Config::path(), |path, error| {
        for line in remove::lines(path, mode, error) {
            println!("{}", paint_outcome(&line, error.is_none(), color));
        }
        if error.is_some() {
            failed = true;
        }
    })?;
    if failed {
        trailing_blank();
        std::process::exit(1);
    }
    Ok(())
}

fn ask_scan(found: &scan::Discovery, color: bool) -> Result<Choice, String> {
    match menu::ask_outside(&found.outsiders, color)? {
        MenuChoice::Exit => Ok(Choice::Stop),
        MenuChoice::ManageAll => Ok(Choice::InitAll),
        MenuChoice::Picks(picks) => Ok(Choice::Pick(picks)),
    }
}

fn run_update(path: Option<String>, all: bool, quiet: bool, force: bool) -> Result<(), String> {
    let selected = update::select_paths(path.as_deref().map(std::path::Path::new), all, &Config::path())?;
    let plans = update::plan(&selected, crate::domain::CLI_VERSION)?;
    if plans.is_empty() {
        println!("No .managed-repo needs an update.");
        return Ok(());
    }
    for plan in &plans {
        println!("{}: {} -> {}", plan.path.display(), plan.from, plan.to);
    }
    println!("Section 2 stays. Section 1 becomes:");
    println!("{COMPAT_RULES}");
    let confirmed = if force {
        true
    } else if quiet {
        return Err("update with --quiet requires --force".to_string());
    } else {
        ask_confirm()?
    };
    if !confirmed {
        println!("SKIP");
        return Ok(());
    }
    update::apply(&plans, crate::domain::CLI_VERSION)?;
    println!("OK");
    Ok(())
}

fn ask_confirm() -> Result<bool, String> {
    loop {
        println!("Update the rules? 1 = yes, 0 = no. Enter = 0.");
        if let Some(answer) = update::parse_confirm(&read_line()?) {
            return Ok(answer);
        }
        println!("Invalid option. Type 1 or 0.");
    }
}

fn read_line() -> Result<String, String> {
    let mut line = String::new();
    io::stdin().read_line(&mut line).map_err(|e| format!("read answer: {e}"))?;
    Ok(line)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_args_parses_as_help_path() {
        let cli = Cli::try_parse_from(["repols"]).unwrap();
        assert!(cli.command.is_none());
    }

    #[test]
    fn help_text_names_the_subcommands() {
        let help = Cli::command().render_help().to_string();
        assert!(help.contains("list"));
        assert!(help.contains("init"));
        assert!(help.contains("scan"));
        assert!(help.contains("update"));
        assert!(help.contains("remove"));
        assert!(help.contains("--no-color"));
        assert!(help.ends_with('\n'));
        assert!(!help.ends_with("\n\n"));
    }

    #[test]
    fn no_color_works_before_and_after_the_command() {
        let before = Cli::try_parse_from(["repols", "--no-color", "list"]).unwrap();
        assert!(before.no_color);
        let after = Cli::try_parse_from(["repols", "list", "--no-color"]).unwrap();
        assert!(after.no_color);
        let plain = Cli::try_parse_from(["repols", "list"]).unwrap();
        assert!(!plain.no_color);
    }

    #[test]
    fn list_is_offline_and_sorts_by_updated_unless_asked() {
        let cli = Cli::try_parse_from(["repols", "list"]).unwrap();
        match cli.command {
            Some(Command::List { fetch, sort }) => {
                assert!(!fetch);
                assert_eq!(sort, "updated");
            }
            other => panic!("list esperado, veio {other:?}"),
        }
        let cli = Cli::try_parse_from(["repols", "list", "--fetch", "--sort", "name,status"]).unwrap();
        match cli.command {
            Some(Command::List { fetch, sort }) => {
                assert!(fetch);
                assert_eq!(sort, "name,status");
            }
            other => panic!("list esperado, veio {other:?}"),
        }
    }

    #[test]
    fn outcome_is_green_on_success_and_red_on_failure() {
        let path = std::path::Path::new(r"D:\proj\cast");
        let ok = outcome_lines(path, None);
        assert_eq!(ok, vec![r"D:\proj\cast is now managed by me."]);
        let painted = paint_outcome(&ok[0], true, true);
        assert!(painted.contains("\u{1b}[32m"));
        let fail = outcome_lines(path, Some("not a folder"));
        assert_eq!(
            fail,
            vec![
                r"D:\proj\cast could not be managed because:".to_string(),
                "[not a folder]".to_string(),
            ]
        );
        assert!(paint_outcome(&fail[0], false, true).contains("\u{1b}[31m"));
        assert!(paint_outcome(&fail[1], false, true).contains("\u{1b}[31m"));
        assert_eq!(paint_outcome(&ok[0], true, false), ok[0]);
    }

    #[test]
    fn a_missing_repo_is_asked_in_red() {
        let path = std::path::Path::new(r"D:\proj\gone");
        let line = missing_prompt(path);
        assert_eq!(line, r"D:\proj\gone was not found. Do you want to: ");
        assert!(paint_outcome(&line, false, true).contains("\u{1b}[31m"));
    }

    #[test]
    fn an_outdated_repo_is_asked_in_yellow() {
        let path = std::path::Path::new(r"D:\proj\old");
        let line = update_prompt(path, "0.1.0", "0.2.0");
        assert_eq!(
            line,
            r"D:\proj\old needs an update from 0.1.0 to 0.2.0. Do you want to: "
        );
        let painted = paint_update(&line, true);
        assert!(painted.contains("\u{1b}[93m"));
        assert!(!painted.contains("\u{1b}[31m"));
        assert_eq!(paint_update(&line, false), line);
    }
}
