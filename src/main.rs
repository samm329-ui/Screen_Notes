fn main() {
    if let Err(error) = screen_notes_app::run() {
        eprintln!("Screen Notes failed to start: {error:#}");
        std::process::exit(1);
    }
}
