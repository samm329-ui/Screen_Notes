//! Fallback for platforms without a native backend. Keeping these stubs means
//! the workspace still compiles on, for example, the BSDs; the app runs, but
//! windows cannot be moved, pinned or resized natively.

use screen_notes_domain::{DisplayInfo, WindowRect};

pub fn primary_display() -> DisplayInfo {
    DisplayInfo::default()
}

pub fn make_card_window(_title: &str) {}

/// No dialog backend on this platform; the app layer writes startup
/// failures to the log file before calling this.
pub fn show_error_dialog(_title: &str, _message: &str) {}

pub fn set_always_on_top(_title: &str, _enabled: bool) -> bool {
    false
}

pub fn move_window(_title: &str, _x: f32, _y: f32) -> bool {
    false
}

pub fn resize_and_move_window(_title: &str, _x: f32, _y: f32, _width: f32, _height: f32) -> bool {
    false
}

pub fn start_window_drag(_title: &str) -> bool {
    false
}

pub fn start_window_resize(_title: &str) -> bool {
    false
}

pub fn left_button_down() -> bool {
    false
}

pub fn window_bounds(_title: &str) -> Option<WindowRect> {
    None
}

pub fn cursor_position(_title: &str) -> (f32, f32) {
    (0.0, 0.0)
}

pub fn read_clipboard_text() -> Option<String> {
    None
}
