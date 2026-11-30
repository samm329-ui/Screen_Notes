//! Desktop platform adapter. All Windows-specific code is confined here so
//! the domain, services and animation crates remain portable to mobile.

use screen_notes_domain::{DisplayInfo, DockCorner, WindowRect};

/// Unique title token used to locate a GPUI window from native code.
/// Each note window is created with a title containing its id.
pub fn note_window_title(note_id: &str) -> String {
    format!("Screen Notes · {}", note_id)
}

pub fn dock_window_title() -> &'static str {
    "Screen Notes Dock"
}

/// Primary display geometry in logical pixels.
#[cfg(target_os = "windows")]
pub fn primary_display() -> DisplayInfo {
    use windows::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_CXSCREEN, SM_CYSCREEN};
    let width = unsafe { GetSystemMetrics(SM_CXSCREEN) } as f32;
    let height = unsafe { GetSystemMetrics(SM_CYSCREEN) } as f32;
    DisplayInfo {
        width: width.max(800.0),
        height: height.max(600.0),
        scale_factor: 1.0,
    }
}

#[cfg(not(target_os = "windows"))]
pub fn primary_display() -> DisplayInfo {
    DisplayInfo::default()
}

/// Applies native always-on-top to a window identified by its unique title.
/// Returns false when no matching window exists, so callers can report the
/// limitation rather than pretend the pin succeeded.
#[cfg(target_os = "windows")]
pub fn set_always_on_top(title: &str, enabled: bool) -> bool {
    use windows::core::HSTRING;
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{
        FindWindowW, SetWindowPos, HWND_NOTOPMOST, HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOMOVE,
        SWP_NOSIZE,
    };

    let wide = HSTRING::from(title);
    let handle: HWND = unsafe { FindWindowW(None, &wide) }.unwrap_or_default();
    if handle.0.is_null() {
        return false;
    }
    let insertion = if enabled { HWND_TOPMOST } else { HWND_NOTOPMOST };
    let result = unsafe {
        SetWindowPos(
            handle,
            Some(insertion),
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
        )
    };
    result.is_ok()
}

#[cfg(not(target_os = "windows"))]
pub fn set_always_on_top(_title: &str, _enabled: bool) -> bool {
    false
}

/// Physical thickness of a window's invisible resize border. GPUI treats the
/// bounds it is given as the *client* area, but `SetWindowPos` sizes the outer
/// window, so every manual resize/move has to add this back or the client
/// shrinks by the border on each animation step.
#[cfg(target_os = "windows")]
fn window_border(handle: windows::Win32::Foundation::HWND) -> (i32, i32) {
    use windows::Win32::Foundation::RECT;
    use windows::Win32::UI::WindowsAndMessaging::{GetClientRect, GetWindowRect};

    let mut outer = RECT::default();
    let mut client = RECT::default();
    unsafe {
        let _ = GetWindowRect(handle, &mut outer);
        let _ = GetClientRect(handle, &mut client);
    }
    (
        (outer.right - outer.left) - (client.right - client.left),
        (outer.bottom - outer.top) - (client.bottom - client.top),
    )
}

/// Moves a native window identified by its unique title. Used by the Genie
/// animation to converge the card toward the basket icon. `x`/`y` are logical
/// client-area coordinates, matching GPUI's own `window.bounds()`.
#[cfg(target_os = "windows")]
pub fn move_window(title: &str, x: f32, y: f32) -> bool {
    use windows::core::HSTRING;
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::HiDpi::GetDpiForWindow;
    use windows::Win32::UI::WindowsAndMessaging::{
        FindWindowW, SetWindowPos, SWP_NOACTIVATE, SWP_NOSIZE, SWP_NOZORDER,
    };

    let wide = HSTRING::from(title);
    let handle: HWND = unsafe { FindWindowW(None, &wide) }.unwrap_or_default();
    if handle.0.is_null() {
        return false;
    }
    // GPUI geometry is logical pixels; SetWindowPos takes physical pixels.
    let dpi = unsafe { GetDpiForWindow(handle) } as f32;
    let scale = (dpi / 96.0).max(1.0);
    let (border_w, border_h) = window_border(handle);
    unsafe {
        SetWindowPos(
            handle,
            None,
            (x * scale).round() as i32 - border_w / 2,
            (y * scale).round() as i32 - border_h / 2,
            0,
            0,
            SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
        )
    }
    .is_ok()
}

#[cfg(not(target_os = "windows"))]
pub fn move_window(_title: &str, _x: f32, _y: f32) -> bool {
    false
}

/// Moves and resizes a native window in one `SetWindowPos` call. Doing both
/// together avoids the one-frame gap you get from a separate resize + move,
/// which is visible as a judder while the dock expands or a note animates.
/// `width`/`height` are client-area sizes; the invisible border is added around
/// them so the layout keeps the exact size GPUI measured.
#[cfg(target_os = "windows")]
pub fn resize_and_move_window(title: &str, x: f32, y: f32, width: f32, height: f32) -> bool {
    use windows::core::HSTRING;
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::HiDpi::GetDpiForWindow;
    use windows::Win32::UI::WindowsAndMessaging::{
        FindWindowW, SetWindowPos, SWP_NOACTIVATE, SWP_NOZORDER,
    };

    let wide = HSTRING::from(title);
    let handle: HWND = unsafe { FindWindowW(None, &wide) }.unwrap_or_default();
    if handle.0.is_null() {
        return false;
    }
    let scale = (unsafe { GetDpiForWindow(handle) } as f32 / 96.0).max(1.0);
    let (border_w, border_h) = window_border(handle);
    unsafe {
        SetWindowPos(
            handle,
            None,
            (x * scale).round() as i32 - border_w / 2,
            (y * scale).round() as i32 - border_h / 2,
            (width * scale).round() as i32 + border_w,
            (height * scale).round() as i32 + border_h,
            SWP_NOZORDER | SWP_NOACTIVATE,
        )
    }
    .is_ok()
}

#[cfg(not(target_os = "windows"))]
pub fn resize_and_move_window(_title: &str, _x: f32, _y: f32, _width: f32, _height: f32) -> bool {
    false
}

/// Which screen axis the genie strip points along.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GenieAxis {
    Horizontal,
    Vertical,
}

/// Clips a window to a tapered strip anchored on the side facing the dock.
/// The native window keeps its own rectangular bounds, so this is the part
/// that actually *deforms* the silhouette instead of merely scaling it.
/// `width`/`height` are logical pixels of the current window bounds;
/// `direction` is +1 toward the right/bottom edge and -1 toward the left/top.
#[cfg(target_os = "windows")]
pub fn set_genie_region(
    title: &str,
    width: f32,
    height: f32,
    axis: GenieAxis,
    direction: i8,
    deformation: f32,
) -> bool {
    use windows::core::HSTRING;
    use windows::Win32::Foundation::{HWND, POINT};
    use windows::Win32::Graphics::Gdi::{CreatePolygonRgn, DeleteObject, SetWindowRgn, WINDING};
    use windows::Win32::UI::HiDpi::GetDpiForWindow;
    use windows::Win32::UI::WindowsAndMessaging::FindWindowW;

    let wide = HSTRING::from(title);
    let handle: HWND = unsafe { FindWindowW(None, &wide) }.unwrap_or_default();
    if handle.0.is_null() {
        return false;
    }
    let scale = (unsafe { GetDpiForWindow(handle) } as f32 / 96.0).max(1.0);
    let w = (width * scale).max(4.0);
    let h = (height * scale).max(4.0);
    let d = deformation.clamp(0.0, 1.0);
    let forward = direction >= 0;

    // Build the outline in logical coordinates, then scale to physical ones.
    let mut outline: Vec<(f32, f32)> = Vec::with_capacity(18);
    const STEPS: usize = 8;
    match axis {
        GenieAxis::Horizontal => {
            // The strip keeps the edge nearest the dock and pulls the far
            // edge in. A gentle sine pinch and a top-to-bottom taper give the
            // curved "genie" waist rather than a plain rectangle.
            let strip = w * (1.0 - 0.86 * d);
            let near = if forward { w - strip } else { 0.0 };
            for i in 0..=STEPS {
                let v = i as f32 / STEPS as f32;
                let left = near + strip * (0.04 * d + 0.10 * d * (std::f32::consts::PI * v).sin());
                outline.push((left, h * v));
            }
            for i in (0..=STEPS).rev() {
                let v = i as f32 / STEPS as f32;
                let right = near + strip * (1.0 - 0.20 * d * v);
                outline.push((right, h * v));
            }
        }
        GenieAxis::Vertical => {
            let strip = h * (1.0 - 0.86 * d);
            let near = if forward { h - strip } else { 0.0 };
            for i in 0..=STEPS {
                let v = i as f32 / STEPS as f32;
                let top = near + strip * (0.04 * d + 0.10 * d * (std::f32::consts::PI * v).sin());
                outline.push((w * v, top));
            }
            for i in (0..=STEPS).rev() {
                let v = i as f32 / STEPS as f32;
                let bottom = near + strip * (1.0 - 0.20 * d * v);
                outline.push((w * v, bottom));
            }
        }
    }

    let points: Vec<POINT> = outline
        .into_iter()
        .map(|(px, py)| POINT {
            x: (px * scale).round() as i32,
            y: (py * scale).round() as i32,
        })
        .collect();
    let region = unsafe { CreatePolygonRgn(&points, WINDING) };
    if region.0.is_null() {
        return false;
    }
    // On success Windows takes ownership of the region; on failure we must
    // release it ourselves or every animation frame leaks a GDI object.
    if unsafe { SetWindowRgn(handle, Some(region), true) } == 0 {
        let _ = unsafe { DeleteObject(region.into()) };
        return false;
    }
    true
}

#[cfg(not(target_os = "windows"))]
pub fn set_genie_region(
    _title: &str,
    _width: f32,
    _height: f32,
    _axis: GenieAxis,
    _direction: i8,
    _deformation: f32,
) -> bool {
    false
}

/// Restores the normal rectangular window outline after a genie transition.
#[cfg(target_os = "windows")]
pub fn clear_window_region(title: &str) -> bool {
    use windows::core::HSTRING;
    use windows::Win32::Foundation::HWND;
    use windows::Win32::Graphics::Gdi::SetWindowRgn;
    use windows::Win32::UI::WindowsAndMessaging::FindWindowW;

    let wide = HSTRING::from(title);
    let handle: HWND = unsafe { FindWindowW(None, &wide) }.unwrap_or_default();
    if handle.0.is_null() {
        return false;
    }
    (unsafe { SetWindowRgn(handle, None, true) }) != 0
}

#[cfg(not(target_os = "windows"))]
pub fn clear_window_region(_title: &str) -> bool {
    false
}

/// Begin a native window drag from a custom title-bar element. `x`/`y` are
/// logical GPUI coordinates; Windows needs physical pixels.
#[cfg(target_os = "windows")]
pub fn start_window_drag(title: &str) -> bool {
    use windows::core::HSTRING;
    use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
    use windows::Win32::UI::Input::KeyboardAndMouse::ReleaseCapture;
    use windows::Win32::UI::WindowsAndMessaging::{
        FindWindowW, SendMessageW, HTCAPTION, WM_NCLBUTTONDOWN,
    };

    let wide = HSTRING::from(title);
    let handle: HWND = unsafe { FindWindowW(None, &wide) }.unwrap_or_default();
    if handle.0.is_null() {
        return false;
    }
    unsafe {
        // GPUI still owns mouse capture from the click that started this
        // gesture. Windows only treats WM_NCLBUTTONDOWN as the start of a
        // window move once that capture is released. SendMessage (rather than
        // PostMessage) also enters the modal move loop synchronously, so the
        // window actually follows the pointer.
        let _ = ReleaseCapture();
        SendMessageW(
            handle,
            WM_NCLBUTTONDOWN,
            Some(WPARAM(HTCAPTION as usize)),
            Some(LPARAM(0)),
        );
    }
    true
}

#[cfg(not(target_os = "windows"))]
pub fn start_window_drag(_title: &str) -> bool {
    false
}

/// Begin a native resize from the bottom-right corner of a custom-drawn
/// window. Windows owns pointer capture for the whole gesture, so the pointer
/// may leave the small grip without stopping the resize.
#[cfg(target_os = "windows")]
pub fn start_window_resize(title: &str) -> bool {
    use windows::core::HSTRING;
    use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
    use windows::Win32::UI::Input::KeyboardAndMouse::ReleaseCapture;
    use windows::Win32::UI::WindowsAndMessaging::{
        FindWindowW, SendMessageW, HTBOTTOMRIGHT, WM_NCLBUTTONDOWN,
    };

    let wide = HSTRING::from(title);
    let handle: HWND = unsafe { FindWindowW(None, &wide) }.unwrap_or_default();
    if handle.0.is_null() {
        return false;
    }
    unsafe {
        let _ = ReleaseCapture();
        SendMessageW(
            handle,
            WM_NCLBUTTONDOWN,
            Some(WPARAM(HTBOTTOMRIGHT as usize)),
            Some(LPARAM(0)),
        );
    }
    true
}

#[cfg(not(target_os = "windows"))]
pub fn start_window_resize(_title: &str) -> bool {
    false
}

/// True while the primary mouse button is held. Used to detect the end of a
/// native drag or resize gesture, which Windows handles outside GPUI.
#[cfg(target_os = "windows")]
pub fn left_button_down() -> bool {
    use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON};
    unsafe { (GetAsyncKeyState(VK_LBUTTON.0 as i32) as u16 & 0x8000) != 0 }
}

#[cfg(not(target_os = "windows"))]
pub fn left_button_down() -> bool {
    false
}

/// Current on-screen bounds of a named window, in logical pixels. These are
/// *client-area* coordinates, matching GPUI's `window.bounds()`, so callers can
/// feed them straight back into `move_window`/`resize_and_move_window`.
#[cfg(target_os = "windows")]
pub fn window_bounds(title: &str) -> Option<WindowRect> {
    use windows::core::HSTRING;
    use windows::Win32::Foundation::{HWND, POINT, RECT};
    use windows::Win32::Graphics::Gdi::ClientToScreen;
    use windows::Win32::UI::HiDpi::GetDpiForWindow;
    use windows::Win32::UI::WindowsAndMessaging::{FindWindowW, GetClientRect};

    let wide = HSTRING::from(title);
    let handle: HWND = unsafe { FindWindowW(None, &wide) }.ok()?;
    let mut client = RECT::default();
    unsafe { GetClientRect(handle, &mut client) }.ok()?;
    let mut origin = POINT::default();
    if !unsafe { ClientToScreen(handle, &mut origin) }.as_bool() {
        return None;
    }
    let scale = (unsafe { GetDpiForWindow(handle) } as f32 / 96.0).max(1.0);
    Some(WindowRect::new(
        origin.x as f32 / scale,
        origin.y as f32 / scale,
        (client.right - client.left) as f32 / scale,
        (client.bottom - client.top) as f32 / scale,
    ))
}

#[cfg(not(target_os = "windows"))]
pub fn window_bounds(_title: &str) -> Option<WindowRect> {
    None
}

/// Current cursor position in the logical pixel space of the given window.
/// GPUI reports window-local coordinates; dragging needs a stable global
/// reference even while the window itself is moving.
#[cfg(target_os = "windows")]
pub fn cursor_position(title: &str) -> (f32, f32) {
    use windows::core::HSTRING;
    use windows::Win32::Foundation::{HWND, POINT};
    use windows::Win32::UI::HiDpi::GetDpiForWindow;
    use windows::Win32::UI::WindowsAndMessaging::{FindWindowW, GetCursorPos};

    let wide = HSTRING::from(title);
    let handle: HWND = unsafe { FindWindowW(None, &wide) }.unwrap_or_default();
    let mut point = POINT::default();
    let _ = unsafe { GetCursorPos(&mut point) };
    let scale = if handle.0.is_null() {
        1.0
    } else {
        (unsafe { GetDpiForWindow(handle) } as f32 / 96.0).max(1.0)
    };
    (point.x as f32 / scale, point.y as f32 / scale)
}

#[cfg(not(target_os = "windows"))]
pub fn cursor_position(_title: &str) -> (f32, f32) {
    (0.0, 0.0)
}

/// Reads plain text from the system clipboard. GPUI's own clipboard path is
/// used first by the UI; this is the native fallback for text-only sources.
#[cfg(target_os = "windows")]
pub fn read_clipboard_text() -> Option<String> {
    use windows::Win32::Foundation::HGLOBAL;
    use windows::Win32::System::DataExchange::{
        CloseClipboard, GetClipboardData, OpenClipboard,
    };
    use windows::Win32::System::Ole::CF_UNICODETEXT;

    unsafe {
        if OpenClipboard(None).is_err() {
            return None;
        }
        let data = GetClipboardData(CF_UNICODETEXT.0 as u32);
        let text = data.ok().and_then(|handle| {
            let pointer = windows::Win32::System::Memory::GlobalLock(HGLOBAL(handle.0)) as *const u16;
            if pointer.is_null() {
                return None;
            }
            let mut len = 0usize;
            while *pointer.add(len) != 0 {
                len += 1;
            }
            let value = String::from_utf16_lossy(std::slice::from_raw_parts(pointer, len));
            let _ = windows::Win32::System::Memory::GlobalUnlock(HGLOBAL(handle.0));
            Some(value)
        });
        let _ = CloseClipboard();
        text
    }
}

#[cfg(not(target_os = "windows"))]
pub fn read_clipboard_text() -> Option<String> {
    None
}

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
