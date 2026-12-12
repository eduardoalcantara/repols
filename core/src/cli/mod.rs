//! CLI. Sem parâmetros, mostra a ajuda e sai 0.

use std::io::{self, IsTerminal};

use clap::{CommandFactory, Parser, Subcommand};

use crate::collect::load_all;
use crate::config::Config;
use crate::init::init_with;
use crate::managed::COMPAT_RULES;
use crate::render::{self, Layout};
use crate::menu::{self, MenuChoice, RemoveChoice};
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

pub fn run() -> Result<(), String> {
    let cli = match Cli::try_parse() {
        Ok(cli) => cli,
        Err(err) => {
            render::print_opening();
            err.print().map_err(|e| format!("write message: {e}"))?;
            println!();
            std::process::exit(err.exit_code());
        }
    };
    render::print_opening();
    match cli.command {
        None => {
            let mut cmd = Cli::command();
            let help = cmd.render_help();
            println!("{help}");
            Ok(())
        }
        Some(Command::List { fetch, sort }) => {
            let mut repos = {
                let _dots = render::Dots::start();
                let config = Config::load()?;
                load_all(&config.repos, fetch)
            };
            render::sort_repos(&mut repos, &sort);
            let layout = Layout {
                width: render::terminal_width(),
                color: render::color_enabled(std::env::var_os("NO_COLOR").is_some(), io::stdout().is_terminal()),
                show_drive: cfg!(windows),
            };
            print!("{}", render::render(&repos, layout));
            Ok(())
        }
        Some(Command::Init { path }) => {
            let registered = init_with(std::path::Path::new(&path), &Config::path())?;
            println!("OK   {}", registered.display());
            Ok(())
        }
        Some(Command::Scan { path, quiet, force }) => run_scan(path, quiet, force),
        Some(Command::Update { path, all, quiet, force }) => run_update(path, all, quiet, force),
        Some(Command::Remove) => run_remove(),
    }
}

fn run_scan(path: Option<String>, quiet: bool, force: bool) -> Result<(), String> {
    let found = {
        let _dots = render::Dots::start();
        if let Some(path) = path {
            scan::discover(std::path::Path::new(&path))?
        } else {
            scan::discover_all_drives()
        }
    };
    println!("Managed: {}", found.managed.len());
    for repo in &found.managed {
        println!("  {}", repo.display());
    }
    println!("Not Managed: {}", found.outsiders.len());
    let choice = if let Some(choice) = scan::resolve_choice(quiet, force) {
        choice
    } else {
        let choice = ask_scan(&found)?;
        if !matches!(choice, Choice::Stop) {
            println!();
        }
        choice
    };
    let color = render::color_enabled(std::env::var_os("NO_COLOR").is_some(), io::stdout().is_terminal());
    let mut failed = false;
    scan::execute(&found, choice, &Config::path(), |path, error| {
        print_outcome(path, error, color);
        if error.is_some() {
            failed = true;
        }
    })?;
    if failed {
        println!();
        std::process::exit(1);
    }
    Ok(())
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

fn run_remove() -> Result<(), String> {
    let config = Config::load()?;
    if config.repos.is_empty() {
        println!("No managed repositories.");
        return Ok(());
    }
    let (mode, picks) = match menu::ask_remove(&config.repos)? {
        RemoveChoice::Cancel => return Ok(()),
        RemoveChoice::ListOnly(picks) => (Mode::ListOnly, picks),
        RemoveChoice::ListAndFolder(picks) => (Mode::ListAndFolder, picks),
    };
    println!();
    let color = render::color_enabled(std::env::var_os("NO_COLOR").is_some(), io::stdout().is_terminal());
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
        println!();
        std::process::exit(1);
    }
    Ok(())
}

fn ask_scan(found: &scan::Discovery) -> Result<Choice, String> {
    match menu::ask_outside(&found.outsiders)? {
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
}
