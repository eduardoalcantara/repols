//! Esqueleto da CLI. Subcomandos ganham corpo nas specs seguintes.

use clap::{CommandFactory, Parser, Subcommand};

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
    List,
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
        Some(command) => Err(format!(
            "comando ainda não implementado: {}",
            command_name(&command)
        )),
    }
}

fn command_name(command: &Command) -> &'static str {
    match command {
        Command::List => "list",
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
}
