use std::io::IsTerminal;

fn main() {
    if let Err(err) = repols::cli::run() {
        eprintln!("{} {err}", repols::text::fail());
        // A mensagem de erro já fecha a linha. No terminal, outra quebra vira a segunda linha em branco.
        if !std::io::stderr().is_terminal() {
            eprintln!();
        }
        std::process::exit(1);
    }
    repols::cli::trailing_blank();
}
