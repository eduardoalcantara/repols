fn main() {
    if let Err(err) = repols::cli::run() {
        eprintln!("FAIL {err}");
        eprintln!();
        std::process::exit(1);
    }
    println!();
}
