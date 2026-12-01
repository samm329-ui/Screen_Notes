//! Desktop platform adapter. Native window, display, pointer and clipboard
//! access lives in one module per operating system behind a single API, so the
//! domain, services, animation and view crates stay platform-agnostic.
//!
//! Every window is addressed by the title GPUI gave it. That keeps this crate
//! independent of GPUI's window handles while still letting native code find
//! the exact window it needs to move, resize or pin.

use screen_notes_domain::{DisplayInfo, DockCorner, WindowRect};

/// Unique title token used to locate a GPUI window from native code.
/// Each note window is created with a title containing its id.
pub fn note_window_title(note_id: &str) -> String {
    format!("Screen Notes · {}", note_id)
}

pub fn dock_window_title() -> &'static str {
    "Screen Notes Dock"
}

#[cfg(target_os = "windows")]
mod windows;
#[cfg(target_os = "windows")]
pub use windows::*;

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "linux")]
pub use linux::*;

#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
pub use macos::*;

#[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
mod unsupported;
#[cfg(not(any(target_os = "windows", target_os = "linux", target_os = "macos")))]
pub use unsupported::*;

/// Chooses a safe, slightly cascaded position for a new note so multiple
/// notes never open exactly on top of one another.
pub fn place_new_note(index: usize, display: &DisplayInfo) -> WindowRect {
    let width = 320.0f32.min(display.width - 32.0);
    let height = 260.0f32.min(display.height - 32.0);
    let step = 26.0;
    let x = 80.0 + (index as f32 % 8.0) * step;
    let y = 80.0 + (index as f32 % 6.0) * step;
    WindowRect::new(x, y, width, height).clamp_to(display.bounds())
}

/// Dock geometry for a chosen corner. The dock is compact and never dragged.
pub fn dock_bounds_for(display: &DisplayInfo, offset: f32, corner: DockCorner) -> WindowRect {
    let width = 64.0f32;
    let height = 180.0f32.min(display.height - 48.0);
    let (x, y) = match corner {
        DockCorner::TopLeft => (offset, offset),
        DockCorner::TopRight => (display.width - width - offset, offset),
        DockCorner::BottomLeft => (offset, display.height - height - offset),
        DockCorner::BottomRight => (display.width - width - offset, display.height - height - offset),
        DockCorner::RightCenter => (display.width - width - offset, (display.height - height) / 2.0),
    };
    WindowRect::new(x, y, width, height)
}

/// Backwards-compatible right-centred dock geometry.
pub fn dock_bounds(display: &DisplayInfo, offset: f32) -> WindowRect {
    dock_bounds_for(display, offset, DockCorner::RightCenter)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn note_titles_are_unique_per_id() {
        assert_ne!(note_window_title("a"), note_window_title("b"));
        assert!(note_window_title("a").starts_with("Screen Notes"));
    }

    #[test]
    fn new_notes_cascade() {
        let display = DisplayInfo::default();
        let first = place_new_note(0, &display);
        let second = place_new_note(1, &display);
        assert_ne!(first.x, second.x);
        assert!(first.x + first.width <= display.width);
    }

    #[test]
    fn dock_is_compact_and_right_aligned() {
        let display = DisplayInfo::default();
        let bounds = dock_bounds(&display, 12.0);
        assert!(bounds.width <= 64.0);
        assert!(bounds.x + bounds.width <= display.width);
        assert!(bounds.y >= 0.0);
    }

    #[test]
    fn native_gestures_ignore_unknown_windows() {
        let missing = "Screen Notes · no-such-window";
        assert!(!start_window_drag(missing));
        assert!(!start_window_resize(missing));
    }
}
