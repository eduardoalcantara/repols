//! CLI. Sem parâmetros, mostra a ajuda e sai 0.

use std::io::{self, IsTerminal};

use clap::{CommandFactory, Parser, Subcommand};

use crate::collect::load_all;
use crate::config::Config;
use crate::init::init_with;
use crate::managed::COMPAT_RULES;
use crate::render::{self, Layout};
use crate::scan::{self, Choice, Menu};
use crate::update;

#[derive(Debug, Parser)]
#[command(
    name = "repols",
    version,
    about = "Visão global dos repositórios git locais assistidos por IA",
    disable_help_subcommand = true
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Option<Command>,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Lista os repositórios já gerenciados.
    List {
        /// Busca o remoto antes de contar à frente e atrás.
        #[arg(long)]
        fetch: bool,
        /// Ordem: updated, name, status. Vários campos separados por vírgula.
        #[arg(long, value_name = "CAMPOS", default_value = "updated")]
        sort: String,
    },
    /// Cria o .managed-repo e registra o repositório.
    Init {
        path: String,
    },
    /// Procura repositórios git e oferece inicializar os de fora.
    Scan {
        path: Option<String>,
        /// Não pergunta. Sem --force, termina sem inicializar.
        #[arg(long)]
        quiet: bool,
        /// Com --quiet, inicializa todos os que estão de fora.
        #[arg(long)]
        force: bool,
    },
    /// Atualiza as regras do .managed-repo quando a versão é anterior.
    Update {
        path: Option<String>,
        /// Atualiza todos os repositórios do config.
        #[arg(long)]
        all: bool,
        /// Não pergunta. Exige --force para gravar.
        #[arg(long)]
        quiet: bool,
        /// Grava sem confirmação.
        #[arg(long)]
        force: bool,
    },
}

pub fn run() -> Result<(), String> {
    let cli = Cli::parse();
    match cli.command {
        None => {
            let mut cmd = Cli::command();
            let help = cmd.render_help();
            println!("{help}");
            Ok(())
        }
        Some(Command::List { fetch, sort }) => {
            let config = Config::load()?;
            let mut repos = load_all(&config.repos, fetch);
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
    }
}

fn run_scan(path: Option<String>, quiet: bool, force: bool) -> Result<(), String> {
    let found = if let Some(path) = path {
        scan::discover(std::path::Path::new(&path))?
    } else {
        scan::discover_all_drives()
    };
    println!("Gerenciados: {}", found.managed.len());
    for repo in &found.managed {
        println!("  {}", repo.display());
    }
    println!("De fora: {}", found.outsiders.len());
    for (index, repo) in found.outsiders.iter().enumerate() {
        println!("  {} {}", index + 1, repo.display());
    }
    let choice = if let Some(choice) = scan::resolve_choice(quiet, force) {
        choice
    } else {
        ask_scan(&found)?
    };
    scan::execute(&found, choice, &Config::path())?;
    println!("OK");
    Ok(())
}

fn ask_scan(found: &scan::Discovery) -> Result<Choice, String> {
    loop {
        println!("0 = terminar, 1 = inicializar todos os de fora, 2 = ticar na lista. Enter = 0.");
        match scan::parse_menu(&read_line()?) {
            Some(Menu::Stop) => return Ok(Choice::Stop),
            Some(Menu::InitAll) => return Ok(Choice::InitAll),
            Some(Menu::Pick) => {
                println!("Números separados por espaço. Enter = nenhum.");
                let picks = scan::parse_picks(&read_line()?, found.outsiders.len())?;
                return Ok(Choice::Pick(picks));
            }
            None => println!("Opção inválida. Digite 0, 1 ou 2."),
        }
    }
}

fn run_update(path: Option<String>, all: bool, quiet: bool, force: bool) -> Result<(), String> {
    let selected = update::select_paths(path.as_deref().map(std::path::Path::new), all, &Config::path())?;
    let plans = update::plan(&selected, crate::domain::CLI_VERSION)?;
    if plans.is_empty() {
        println!("Nenhum .managed-repo precisa de atualização.");
        return Ok(());
    }
    for plan in &plans {
        println!("{}: {} -> {}", plan.path.display(), plan.from, plan.to);
    }
    println!("A seção 2 permanece. A seção 1 fica assim:");
    println!("{COMPAT_RULES}");
    let confirmed = if force {
        true
    } else if quiet {
        return Err("atualização com --quiet exige --force".to_string());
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
        println!("Atualizar as regras? 1 = sim, 0 = não. Enter = 0.");
        if let Some(answer) = update::parse_confirm(&read_line()?) {
            return Ok(answer);
        }
        println!("Opção inválida. Digite 1 ou 0.");
    }
}

fn read_line() -> Result<String, String> {
    let mut line = String::new();
    io::stdin().read_line(&mut line).map_err(|e| format!("ler resposta: {e}"))?;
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
}
