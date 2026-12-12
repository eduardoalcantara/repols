//! CLI. Sem parâmetros, mostra a ajuda e sai 0.

use std::io::{self, IsTerminal};

use clap::{CommandFactory, Parser, Subcommand};

use crate::collect::load_all;
use crate::config::Config;
use crate::render::{self, Layout};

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
    Init { path: String },
    /// Procura repositórios git e oferece inicializar os de fora.
    Scan { path: Option<String> },
    /// Atualiza as regras do .managed-repo quando a versão é anterior.
    Update { path: Option<String> },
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
        Some(command) => Err(format!(
            "comando ainda não implementado: {}",
            command_name(&command)
        )),
    }
}

fn command_name(command: &Command) -> &'static str {
    match command {
        Command::List { .. } => "list",
        Command::Init { .. } => "init",
        Command::Scan { .. } => "scan",
        Command::Update { .. } => "update",
    }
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
