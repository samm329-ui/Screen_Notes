//! X11 backend.
//!
//! Linux has no single windowing API to target: Wayland deliberately forbids
//! applications from positioning their own windows, so the native geometry
//! path here is X11 (including XWayland). Under a pure Wayland session GPUI
//! still runs, but moves are refused by the compositor and every function here
//! simply fails, which the app treats as "no native geometry available".
//!
//! Windows are addressed by title the same way as on Win32. One X connection is
//! shared for the life of the process, and resolved titles are cached: the
//! animation loop asks for the same two or three titles on every frame, and a
//! full window-tree walk per frame would be needlessly expensive.

use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

use screen_notes_domain::{DisplayInfo, WindowRect};
use x11rb::connection::Connection;
use x11rb::protocol::xproto::{
    Atom, AtomEnum, ClientMessageEvent, ConfigureWindowAux, ConnectionExt as _, EventMask,
    KeyButMask, Window,
};
use x11rb::rust_connection::RustConnection;

fn with_x11<R>(f: impl FnOnce(&mut X11) -> R) -> Option<R> {
    static CONNECTION: OnceLock<Option<Mutex<X11>>> = OnceLock::new();
    let shared = CONNECTION.get_or_init(|| X11::connect().ok().map(Mutex::new));
    shared.as_ref().map(|state| f(&mut state.lock().unwrap_or_else(|e| e.into_inner())))
}

struct Atoms {
    net_wm_name: Atom,
    utf8_string: Atom,
    net_wm_state: Atom,
    net_wm_state_above: Atom,
    net_wm_moveresize: Atom,
}

struct X11 {
    conn: RustConnection,
    root: Window,
    screen_num: usize,
    scale: f32,
    atoms: Atoms,
    resolved: HashMap<String, Window>,
}

impl X11 {
    fn connect() -> Result<Self, Box<dyn std::error::Error>> {
        let (conn, screen_num) = x11rb::connect(None)?;
        let root = conn
            .setup()
            .roots
            .get(screen_num)
            .ok_or("no X screen")?
            .root;
        let atoms = Atoms {
            net_wm_name: intern(&conn, "_NET_WM_NAME")?,
            utf8_string: intern(&conn, "UTF8_STRING")?,
            net_wm_state: intern(&conn, "_NET_WM_STATE")?,
            net_wm_state_above: intern(&conn, "_NET_WM_STATE_ABOVE")?,
            net_wm_moveresize: intern(&conn, "_NET_WM_MOVERESIZE")?,
        };
        let mut state = Self {
            conn,
            root,
            screen_num,
            scale: 1.0,
            atoms,
            resolved: HashMap::new(),
        };
        // GPUI resolves the scale factor from the same sources, in the same
        // order, so window geometry divided by this value matches the logical
        // pixels GPUI reports in `window.bounds()`.
        state.scale = state.resolve_scale();
        Ok(state)
    }

    /// GPUI resolves the scale factor from three sources in this order, and
    /// window geometry only matches `window.bounds()` if we pick the same one:
    /// the `GPUI_X11_SCALE_FACTOR` override, `Xft.dpi`, then the physical size
    /// of the primary monitor.
    fn resolve_scale(&self) -> f32 {
        if let Ok(raw) = std::env::var("GPUI_X11_SCALE_FACTOR") {
            let raw = raw.trim().to_ascii_lowercase();
            if raw == "randr" {
                return self.randr_scale().unwrap_or(1.0);
            }
            if let Ok(scale) = raw.parse::<f32>() {
                if scale > 0.0 && scale.is_finite() {
                    return scale;
                }
            }
        }
        if let Some(dpi) = self.xft_dpi() {
            return dpi / 96.0;
        }
        self.randr_scale().unwrap_or(1.0)
    }

    /// RandR 1.5 monitor geometry, used only when nothing else names a scale.
    /// Returns the primary monitor's factor, or the first usable monitor's.
    fn randr_scale(&self) -> Option<f32> {
        use x11rb::protocol::randr::ConnectionExt as _;
        let version = self.conn.randr_query_version(1, 6).ok()?.reply().ok()?;
        if version.major_version < 1 || (version.major_version == 1 && version.minor_version < 5) {
            return None;
        }
        let monitors = self
            .conn
            .randr_get_monitors(self.root, true)
            .ok()?
            .reply()
            .ok()?;
        let mut fallback = None;
        for monitor in monitors.monitors {
            if monitor.width_in_millimeters == 0 || monitor.height_in_millimeters == 0 {
                continue;
            }
            let scale = monitor_scale(
                monitor.width as u32,
                monitor.height as u32,
                monitor.width_in_millimeters as u64,
                monitor.height_in_millimeters as u64,
            );
            if monitor.primary {
                return Some(scale);
            }
            fallback.get_or_insert(scale);
        }
        fallback
    }

    fn xft_dpi(&self) -> Option<f32> {
        let reply = self
            .conn
            .get_property(
                false,
                self.root,
                AtomEnum::RESOURCE_MANAGER,
                AtomEnum::STRING,
                0,
                1 << 16,
            )
            .ok()?
            .reply()
            .ok()?;
        let text = String::from_utf8_lossy(&reply.value);
        for line in text.lines() {
            if let Some(value) = line.trim().strip_prefix("Xft.dpi:") {
                if let Ok(dpi) = value.trim().parse::<f32>() {
                    if dpi > 0.0 && dpi.is_finite() {
                        return Some(dpi);
                    }
                }
            }
        }
        None
    }

    /// Resolves a window title to an X window, reusing a previous lookup when
    /// that window still exists.
    fn locate(&mut self, title: &str) -> Option<Window> {
        if let Some(&window) = self.resolved.get(title) {
            if self.alive(window) {
                return Some(window);
            }
            self.resolved.remove(title);
        }
        let window = self.scan(title)?;
        self.resolved.insert(title.to_string(), window);
        Some(window)
    }

    fn alive(&self, window: Window) -> bool {
        self.conn
            .get_window_attributes(window)
            .ok()
            .and_then(|cookie| cookie.reply().ok())
            .is_some()
    }

    /// Breadth-first walk of the window tree. Top-level GPUI windows are direct
    /// children of the root, but a couple of levels of slack covers window
    /// managers that reparent their clients into a frame.
    fn scan(&self, title: &str) -> Option<Window> {
        let mut level = vec![self.root];
        for _ in 0..4 {
            let mut next = Vec::new();
            for parent in level {
                let tree = self.conn.query_tree(parent).ok()?.reply().ok()?;
                for child in tree.children {
                    if self.name_of(child).as_deref() == Some(title) {
                        return Some(child);
                    }
                    next.push(child);
                }
            }
            if next.is_empty() {
                return None;
            }
            level = next;
        }
        None
    }

    fn name_of(&self, window: Window) -> Option<String> {
        let utf8 = self
            .conn
            .get_property(
                false,
                window,
                self.atoms.net_wm_name,
                self.atoms.utf8_string,
                0,
                1024,
            )
            .ok()?
            .reply()
            .ok()?;
        if !utf8.value.is_empty() {
            return String::from_utf8(utf8.value).ok();
        }
        let legacy = self
            .conn
            .get_property(false, window, AtomEnum::WM_NAME, AtomEnum::STRING, 0, 1024)
            .ok()?
            .reply()
            .ok()?;
        if legacy.value.is_empty() {
            None
        } else {
            Some(String::from_utf8_lossy(&legacy.value).into_owned())
        }
    }

    fn move_to(&mut self, window: Window, x: f32, y: f32) -> bool {
        let scale = self.scale;
        let aux = ConfigureWindowAux::new()
            .x((x * scale).round() as i32)
            .y((y * scale).round() as i32);
        let sent = self.conn.configure_window(window, &aux).is_ok();
        sent && self.flush()
    }

    fn flush(&mut self) -> bool {
        self.conn.flush().is_ok()
    }

    /// Sends `_NET_WM_STATE` / `_NET_WM_MOVERESIZE` to the root window, which
    /// is where the window manager listens for client requests.
    fn client_message(&mut self, window: Window, kind: Atom, data: [u32; 5]) -> bool {
        let event = ClientMessageEvent::new(32, window, kind, data);
        let mask = EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY;
        let sent = self
            .conn
            .send_event(false, self.root, mask, event)
            .is_ok();
        sent && self.flush()
    }

    /// EWMH `_NET_WM_MOVERESIZE` payload:
    /// `[x_root, y_root, direction, button, source]`. The coordinates are the
    /// pointer position where the gesture began, not the window, and the source
    /// is 1 for a normal application request.
    fn wm_moveresize(&mut self, window: Window, direction: u32) -> bool {
        let pointer = self
            .conn
            .query_pointer(self.root)
            .ok()
            .and_then(|cookie| cookie.reply().ok());
        let Some(pointer) = pointer else {
            return false;
        };
        let data = [
            pointer.root_x as u32,
            pointer.root_y as u32,
            direction,
            1, // left mouse button
            1, // source: application
        ];
        self.client_message(window, self.atoms.net_wm_moveresize, data)
    }
}

fn intern(conn: &RustConnection, name: &str) -> Result<Atom, Box<dyn std::error::Error>> {
    Ok(conn.intern_atom(false, name.as_bytes())?.reply()?.atom)
}

/// Logical scale implied by a monitor's pixel and millimetre size. GPUI
/// quantizes that ratio to 1/12 steps and clamps it, so the same formula is
/// repeated here rather than inventing a nicer value.
fn monitor_scale(width_px: u32, height_px: u32, width_mm: u64, height_mm: u64) -> f32 {
    const MM_PER_INCH: f64 = 25.4;
    const BASE_DPI: f64 = 96.0;
    const QUANTIZE_STEP: f64 = 12.0;
    const MAX_SCALE: f64 = 20.0;

    let pixels_per_mm = ((width_px as f64 * height_px as f64) / (width_mm as f64 * height_mm as f64))
        .sqrt();
    let factor =
        ((pixels_per_mm * (QUANTIZE_STEP * MM_PER_INCH / BASE_DPI)).round() / QUANTIZE_STEP)
            .max(1.0);
    if factor <= MAX_SCALE {
        factor as f32
    } else {
        1.0
    }
}

/// Primary display geometry in logical pixels.
pub fn primary_display() -> DisplayInfo {
    with_x11(|state| {
        let screen = &state.conn.setup().roots[state.screen_num];
        DisplayInfo {
            width: (screen.width_in_pixels as f32 / state.scale).max(800.0),
            height: (screen.height_in_pixels as f32 / state.scale).max(600.0),
            scale_factor: state.scale,
        }
    })
    .unwrap_or_default()
}

/// X11 clients draw their own chrome already, so there is nothing to strip.
pub fn make_card_window(_title: &str) {}

/// No dialog backend on Linux yet; the app layer writes startup failures to
/// the log file before calling this.
pub fn show_error_dialog(_title: &str, _message: &str) {}

/// Sets `_NET_WM_STATE_ABOVE`, the EWMH request every major window manager
/// understands. Returns false when the request could not be delivered.
pub fn set_always_on_top(title: &str, enabled: bool) -> bool {
    with_x11(|state| {
        let Some(window) = state.locate(title) else {
            return false;
        };
        let action = if enabled { 1 } else { 0 };
        let above = state.atoms.net_wm_state_above;
        state.client_message(
            window,
            state.atoms.net_wm_state,
            [action, above, 0, 1, 0],
        )
    })
    .unwrap_or(false)
}

/// Moves a native window to a logical client-area position.
pub fn move_window(title: &str, x: f32, y: f32) -> bool {
    with_x11(|state| {
        let Some(window) = state.locate(title) else {
            return false;
        };
        state.move_to(window, x, y)
    })
    .unwrap_or(false)
}

/// Moves and resizes in a single `ConfigureWindow` request.
pub fn resize_and_move_window(title: &str, x: f32, y: f32, width: f32, height: f32) -> bool {
    with_x11(|state| {
        let Some(window) = state.locate(title) else {
            return false;
        };
        let scale = state.scale;
        let aux = ConfigureWindowAux::new()
            .x((x * scale).round() as i32)
            .y((y * scale).round() as i32)
            .width((width * scale).round().max(1.0) as u32)
            .height((height * scale).round().max(1.0) as u32);
        let sent = state.conn.configure_window(window, &aux).is_ok();
        sent && state.flush()
    })
    .unwrap_or(false)
}

/// Asks the window manager to start an interactive move. X11 has no way for a
/// client to run the move loop itself, so this is a request, not a grab.
pub fn start_window_drag(title: &str) -> bool {
    // _NET_WM_MOVERESIZE_MOVE
    with_x11(|state| state.locate(title).is_some_and(|w| state.wm_moveresize(w, 8)))
        .unwrap_or(false)
}

/// Asks the window manager to start an interactive bottom-right resize.
pub fn start_window_resize(title: &str) -> bool {
    // _NET_WM_MOVERESIZE_SIZE_BOTTOMRIGHT
    with_x11(|state| state.locate(title).is_some_and(|w| state.wm_moveresize(w, 4)))
        .unwrap_or(false)
}

/// True while the primary mouse button is held, queried against the root
/// window so it still works when the pointer leaves the note.
pub fn left_button_down() -> bool {
    with_x11(|state| {
        state
            .conn
            .query_pointer(state.root)
            .ok()
            .and_then(|cookie| cookie.reply().ok())
            .is_some_and(|reply| u16::from(reply.mask) & u16::from(KeyButMask::BUTTON1) != 0)
    })
    .unwrap_or(false)
}

/// Current on-screen bounds of a named window in logical pixels. X11 geometry
/// is physical and parent-relative, so it is translated to root coordinates and
/// divided by the same scale factor GPUI uses.
pub fn window_bounds(title: &str) -> Option<WindowRect> {
    with_x11(|state| {
        let window = state.locate(title)?;
        let geometry = state
            .conn
            .get_geometry(window)
            .ok()?
            .reply()
            .ok()?;
        let origin = state
            .conn
            .translate_coordinates(window, state.root, 0, 0)
            .ok()?
            .reply()
            .ok()?;
        let scale = state.scale;
        Some(WindowRect::new(
            origin.dst_x as f32 / scale,
            origin.dst_y as f32 / scale,
            geometry.width as f32 / scale,
            geometry.height as f32 / scale,
        ))
    })
    .flatten()
}

/// Pointer position in root coordinates, in logical pixels.
pub fn cursor_position(_title: &str) -> (f32, f32) {
    with_x11(|state| {
        let scale = state.scale;
        state
            .conn
            .query_pointer(state.root)
            .ok()
            .and_then(|cookie| cookie.reply().ok())
            .map(|reply| (reply.root_x as f32 / scale, reply.root_y as f32 / scale))
    })
    .flatten()
    .unwrap_or((0.0, 0.0))
}

/// Native clipboard reads are left to GPUI on Linux: X11 clipboard access is an
/// asynchronous protocol with another client, and serving it from the render
/// loop would block the UI. GPUI's own clipboard path handles paste.
pub fn read_clipboard_text() -> Option<String> {
    None
}
