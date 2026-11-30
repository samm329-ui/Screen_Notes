// A GUI app must not own a Win32 console. Debug builds used to pop a black
// terminal window next to the notes; `windows_subsystem` detaches it at link
// time. Pass `--features console` when you deliberately want diagnostics.
#![cfg_attr(all(windows, not(feature = "console")), windows_subsystem = "windows")]

fn main() {
    if let Err(error) = screen_notes_app::run() {
        eprintln!("Screen Notes failed to start: {error:#}");
        std::process::exit(1);
    }
}
