use std::io::IsTerminal;

fn main() {
    if let Err(err) = repols::cli::run() {
        let color = repols::render::color_enabled(
            std::env::args().any(|arg| arg == "--no-color") || std::env::var_os("NO_COLOR").is_some(),
            std::io::stderr().is_terminal(),
        );
        let line = format!("{} {err}", repols::text::fail());
        if repols::render::opening_printed() {
            if repols::render::body_started() {
                repols::render::leading_blank();
            } else {
                repols::render::begin_body();
            }
        }
        eprintln!("{}", repols::render::paint_error(&line, color));
        repols::cli::trailing_blank();
        std::process::exit(1);
    }
    repols::cli::trailing_blank();
}
