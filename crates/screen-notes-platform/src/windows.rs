//! Win32 backend. Windows has first-class APIs for every gesture this app
//! needs, so the implementation here is the reference the other platforms
//! follow.

use screen_notes_domain::{DisplayInfo, WindowRect};

/// Primary display geometry in logical pixels.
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

/// The caption is already hidden by GPUI on Windows, so no card-specific
/// preparation is needed. Present so the app can call this on every platform.
pub fn make_card_window(_title: &str) {}

/// Shows a modal error dialog. Startup failures happen before GPUI creates
/// any window and this binary owns no console, so without a dialog a failed
/// launch looks exactly like "nothing happened" when double-clicked.
pub fn show_error_dialog(title: &str, message: &str) {
    use windows::Win32::UI::WindowsAndMessaging::{
        MessageBoxW, MB_ICONERROR, MB_OK, MB_SETFOREGROUND,
    };

    let title = windows::core::HSTRING::from(title);
    let message = windows::core::HSTRING::from(message);
    unsafe {
        MessageBoxW(
            None,
            &message,
            &title,
            MB_OK | MB_ICONERROR | MB_SETFOREGROUND,
        );
    }
}

/// Applies native always-on-top to a window identified by its unique title.
/// Returns false when no matching window exists, so callers can report the
/// limitation rather than pretend the pin succeeded.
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

/// Physical thickness of a window's invisible resize border. GPUI treats the
/// bounds it is given as the *client* area, but `SetWindowPos` sizes the outer
/// window, so every manual resize/move has to add this back or the client
/// shrinks by the border on each animation step.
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

unsafe fn find(title: &str) -> windows::Win32::Foundation::HWND {
    use windows::core::HSTRING;
    use windows::Win32::UI::WindowsAndMessaging::FindWindowW;
    let wide = HSTRING::from(title);
    FindWindowW(None, &wide).unwrap_or_default()
}

/// Moves a native window identified by its unique title. Used by the note
/// minimize animation to converge the card toward the basket icon. `x`/`y`
/// are logical client-area coordinates, matching GPUI's own `window.bounds()`.
pub fn move_window(title: &str, x: f32, y: f32) -> bool {
    use windows::Win32::UI::HiDpi::GetDpiForWindow;
    use windows::Win32::UI::WindowsAndMessaging::{
        SetWindowPos, SWP_NOACTIVATE, SWP_NOSIZE, SWP_NOZORDER,
    };

    let handle = unsafe { find(title) };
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

/// Moves and resizes a native window in one `SetWindowPos` call. Doing both
/// together avoids the one-frame gap you get from a separate resize + move,
/// which is visible as a judder while the dock expands or a note animates.
/// `width`/`height` are client-area sizes; the invisible border is added around
/// them so the layout keeps the exact size GPUI measured.
pub fn resize_and_move_window(title: &str, x: f32, y: f32, width: f32, height: f32) -> bool {
    use windows::Win32::UI::HiDpi::GetDpiForWindow;
    use windows::Win32::UI::WindowsAndMessaging::{SetWindowPos, SWP_NOACTIVATE, SWP_NOZORDER};

    let handle = unsafe { find(title) };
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

/// Begin a native window drag from a custom title-bar element.
pub fn start_window_drag(title: &str) -> bool {
    use windows::Win32::Foundation::{LPARAM, WPARAM};
    use windows::Win32::UI::Input::KeyboardAndMouse::ReleaseCapture;
    use windows::Win32::UI::WindowsAndMessaging::{
        SendMessageW, HTCAPTION, WM_NCLBUTTONDOWN,
    };

    let handle = unsafe { find(title) };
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

/// Begin a native resize from the bottom-right corner of a custom-drawn
/// window. Windows owns pointer capture for the whole gesture, so the pointer
/// may leave the small grip without stopping the resize.
pub fn start_window_resize(title: &str) -> bool {
    use windows::Win32::Foundation::{LPARAM, WPARAM};
    use windows::Win32::UI::Input::KeyboardAndMouse::ReleaseCapture;
    use windows::Win32::UI::WindowsAndMessaging::{
        SendMessageW, HTBOTTOMRIGHT, WM_NCLBUTTONDOWN,
    };

    let handle = unsafe { find(title) };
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

/// True while the primary mouse button is held. Used to detect the end of a
/// native drag or resize gesture, which Windows handles outside GPUI.
pub fn left_button_down() -> bool {
    use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_LBUTTON};
    unsafe { (GetAsyncKeyState(VK_LBUTTON.0 as i32) as u16 & 0x8000) != 0 }
}

/// Current on-screen bounds of a named window, in logical pixels. These are
/// *client-area* coordinates, matching GPUI's `window.bounds()`, so callers can
/// feed them straight back into `move_window`/`resize_and_move_window`.
pub fn window_bounds(title: &str) -> Option<WindowRect> {
    use windows::Win32::Foundation::{POINT, RECT};
    use windows::Win32::Graphics::Gdi::ClientToScreen;
    use windows::Win32::UI::HiDpi::GetDpiForWindow;
    use windows::Win32::UI::WindowsAndMessaging::GetClientRect;

    let handle = unsafe { find(title) };
    if handle.0.is_null() {
        return None;
    }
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

/// Current cursor position in the logical pixel space of the given window.
/// GPUI reports window-local coordinates; dragging needs a stable global
/// reference even while the window itself is moving.
pub fn cursor_position(title: &str) -> (f32, f32) {
    use windows::Win32::Foundation::POINT;
    use windows::Win32::UI::HiDpi::GetDpiForWindow;
    use windows::Win32::UI::WindowsAndMessaging::GetCursorPos;

    let handle = unsafe { find(title) };
    let mut point = POINT::default();
    let _ = unsafe { GetCursorPos(&mut point) };
    let scale = if handle.0.is_null() {
        1.0
    } else {
        (unsafe { GetDpiForWindow(handle) } as f32 / 96.0).max(1.0)
    };
    (point.x as f32 / scale, point.y as f32 / scale)
}

/// Reads plain text from the system clipboard. GPUI's own clipboard path is
/// used first by the UI; this is the native fallback for text-only sources.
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
