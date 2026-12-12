fn main() {
    if let Err(err) = repols::cli::run() {
        eprintln!("FAIL {err}");
        std::process::exit(1);
    }
}
