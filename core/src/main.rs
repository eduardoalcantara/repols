use std::io::IsTerminal;

fn main() {
    if let Err(err) = repols::cli::run() {
        let color = repols::render::color_enabled(
            std::env::args().any(|arg| arg == "--no-color") || std::env::var_os("NO_COLOR").is_some(),
            std::io::stderr().is_terminal(),
        );
        let line = format!("{} {err}", repols::text::fail());
        if repols::render::opening_printed() {
            repols::render::begin_body("main: antes do FAIL");
        }
        eprintln!("{}", repols::render::paint_error(&line, color));
        repols::cli::trailing_blank("main: fim depois do FAIL");
        std::process::exit(1);
    }
    repols::cli::trailing_blank("main: fim do sucesso");
}
