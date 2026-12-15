//! Cocoa backend.
//!
//! macOS windows are found through `[NSApp windows]` instead of a title search:
//! AppKit already owns the list, and a window's `title` is the same token GPUI
//! sets on Windows. All calls happen on the main thread, which is where both
//! GPUI and AppKit require window access.
//!
//! Coordinates are converted to and from the convention GPUI reports in
//! `window.bounds()`: origin at the top-left of the window's screen, `y`
//! growing downwards, while Cocoa uses a bottom-left origin.

use cocoa::appkit::{NSApplication, NSScreen};
use cocoa::base::{id, nil, NO, YES};
use cocoa::foundation::{NSPoint, NSRect, NSString};
use objc::{class, msg_send, sel, sel_impl};
use screen_notes_domain::{DisplayInfo, WindowRect};

/// `NSFloatingWindowLevel` / `NSNormalWindowLevel`.
const FLOATING_LEVEL: i64 = 3;
const NORMAL_LEVEL: i64 = 0;

/// `NSWindowStyleMaskFullSizeContentView`.
const FULL_SIZE_CONTENT_VIEW: u64 = 1 << 15;

unsafe fn nsstring(value: id) -> Option<String> {
    if value == nil {
        return None;
    }
    let bytes: *const std::os::raw::c_char = msg_send![value, UTF8String];
    if bytes.is_null() {
        return None;
    }
    Some(
        std::ffi::CStr::from_ptr(bytes)
            .to_string_lossy()
            .into_owned(),
    )
}

unsafe fn on_main_thread() -> bool {
    // AppKit may only be touched from the main thread. `cargo test` runs on
    // worker threads, where a window lookup must fail rather than trap.
    let flag: cocoa::base::BOOL = msg_send![class!(NSThread), isMainThread];
    flag != NO
}

unsafe fn window_for(title: &str) -> Option<id> {
    if !on_main_thread() {
        return None;
    }
    let app = NSApplication::sharedApplication(nil);
    if app == nil {
        return None;
    }
    let windows: id = msg_send![app, windows];
    if windows == nil {
        return None;
    }
    let count: usize = msg_send![windows, count];
    for index in 0..count {
        let window: id = msg_send![windows, objectAtIndex: index];
        if window == nil {
            continue;
        }
        let visible: cocoa::base::BOOL = msg_send![window, isVisible];
        if visible == NO {
            continue;
        }
        let window_title: id = msg_send![window, title];
        if nsstring(window_title).as_deref() == Some(title) {
            return Some(window);
        }
    }
    None
}

unsafe fn screen_frame_for(window: id) -> Option<NSRect> {
    let screen: id = msg_send![window, screen];
    let screen = if screen == nil {
        msg_send![class!(NSScreen), mainScreen]
    } else {
        screen
    };
    if screen == nil {
        return None;
    }
    Some(NSScreen::frame(screen))
}

/// Places the window so that GPUI's top-left logical bounds report `x`/`y`.
unsafe fn set_frame(
    window: id,
    x: f32,
    y: f32,
    width: Option<f32>,
    height: Option<f32>,
) -> bool {
    let Some(screen) = screen_frame_for(window) else {
        return false;
    };
    let frame: NSRect = msg_send![window, frame];
    if !frame.size.width.is_finite() || !frame.size.height.is_finite() {
        return false;
    }
    let mut frame = NSRect::new(frame.origin, frame.size);
    if let Some(width) = width {
        frame.size.width = width.max(1.0) as f64;
    }
    if let Some(height) = height {
        frame.size.height = height.max(1.0) as f64;
    }
    frame.origin.x = x as f64 + screen.origin.x;
    frame.origin.y = screen.size.height - (y as f64 - screen.origin.y) - frame.size.height;
    let _: () = msg_send![window, setFrame: frame display: YES];
    true
}

/// Primary display geometry in logical pixels.
pub fn primary_display() -> DisplayInfo {
    unsafe {
        let screen: id = msg_send![class!(NSScreen), mainScreen];
        if screen == nil {
            return DisplayInfo::default();
        }
        let frame = NSScreen::frame(screen);
        let scale = NSScreen::backingScaleFactor(screen);
        DisplayInfo {
            width: (frame.size.width as f32).max(800.0),
            height: (frame.size.height as f32).max(600.0),
            scale_factor: scale as f32,
        }
    }
}

/// Strips the AppKit title bar out of the layout so the card can paint its own
/// header, and hides the stock traffic lights because the card draws its own.
/// Without this a macOS card would show two sets of dots and a 28 px gap.
pub fn make_card_window(title: &str) {
    unsafe {
        let Some(window) = window_for(title) else {
            return;
        };
        let mask: u64 = msg_send![window, styleMask];
        let _: () = msg_send![window, setStyleMask: mask | FULL_SIZE_CONTENT_VIEW];
        let _: () = msg_send![window, setTitlebarAppearsTransparent: YES];
        for index in 0..3usize {
            let button: id = msg_send![window, standardWindowButton: index];
            if button != nil {
                let _: () = msg_send![button, setHidden: YES];
            }
        }
    }
}

/// No dialog backend on macOS yet; the app layer writes startup failures to
/// the log file before calling this.
pub fn show_error_dialog(_title: &str, _message: &str) {}

/// Raises the window to the floating layer, above normal windows but below
/// system panels. Returns false when the window is gone.
pub fn set_always_on_top(title: &str, enabled: bool) -> bool {
    unsafe {
        let Some(window) = window_for(title) else {
            return false;
        };
        let level = if enabled { FLOATING_LEVEL } else { NORMAL_LEVEL };
        let _: () = msg_send![window, setLevel: level];
        true
    }
}

/// Moves a native window to a logical client-area position.
pub fn move_window(title: &str, x: f32, y: f32) -> bool {
    unsafe {
        let Some(window) = window_for(title) else {
            return false;
        };
        set_frame(window, x, y, None, None)
    }
}

/// Moves and resizes a native window in one frame update.
pub fn resize_and_move_window(title: &str, x: f32, y: f32, width: f32, height: f32) -> bool {
    unsafe {
        let Some(window) = window_for(title) else {
            return false;
        };
        set_frame(window, x, y, Some(width), Some(height))
    }
}

/// Starts AppKit's own drag loop with the mouse-down event that triggered this
/// call. AppKit refuses to drag without a live event, which is why the app only
/// calls this from inside a mouse-down handler.
pub fn start_window_drag(title: &str) -> bool {
    unsafe {
        let Some(window) = window_for(title) else {
            return false;
        };
        let event: id = msg_send![class!(NSEvent), currentEvent];
        if event == nil {
            return false;
        }
        let _: () = msg_send![window, performWindowDragWithEvent: event];
        true
    }
}

/// AppKit has no interactive resize loop that a client can start, so the app
/// falls back to tracking the pointer itself. Reported as unsupported.
pub fn start_window_resize(_title: &str) -> bool {
    false
}

/// True while the primary mouse button is held.
pub fn left_button_down() -> bool {
    unsafe {
        let pressed: usize = msg_send![class!(NSEvent), pressedMouseButtons];
        pressed & 1 != 0
    }
}

/// Current on-screen bounds of a named window in logical pixels.
pub fn window_bounds(title: &str) -> Option<WindowRect> {
    unsafe {
        let window = window_for(title)?;
        let frame = cocoa::appkit::NSWindow::frame(window);
        let screen = screen_frame_for(window)?;
        if !frame.size.width.is_finite() || !frame.size.height.is_finite() {
            return None;
        }
        Some(WindowRect::new(
            (frame.origin.x - screen.origin.x) as f32,
            (screen.size.height - frame.origin.y - frame.size.height + screen.origin.y) as f32,
            frame.size.width as f32,
            frame.size.height as f32,
        ))
    }
}

/// Pointer position in the same top-left space as `window_bounds`, measured
/// against the window's own screen so a drag stays accurate on a secondary
/// display. `NSEvent.mouseLocation` is global, with a bottom-left origin.
pub fn cursor_position(title: &str) -> (f32, f32) {
    unsafe {
        let point: NSPoint = msg_send![class!(NSEvent), mouseLocation];
        let screen = window_for(title)
            .and_then(|window| screen_frame_for(window))
            .or_else(|| {
                let main: id = msg_send![class!(NSScreen), mainScreen];
                if main == nil {
                    None
                } else {
                    Some(NSScreen::frame(main))
                }
            });
        let Some(screen) = screen else {
            return (0.0, 0.0);
        };
        (
            (point.x - screen.origin.x) as f32,
            (screen.size.height + screen.origin.y - point.y) as f32,
        )
    }
}

/// Reads plain text from the general pasteboard.
pub fn read_clipboard_text() -> Option<String> {
    unsafe {
        let pasteboard: id = msg_send![class!(NSPasteboard), generalPasteboard];
        if pasteboard == nil {
            return None;
        }
        let kind = NSString::alloc(nil).init_str("public.utf8-plain-text");
        let value: id = msg_send![pasteboard, stringForType: kind];
        nsstring(value)
    }
}
