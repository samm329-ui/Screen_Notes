//! GPUI presentation layer for Screen Notes.
//!
//! All persistence and domain work is delegated to tested crates. This layer
//! only maps user interaction to service calls and renders domain state.
#![recursion_limit = "256"]

mod icons;

use anyhow::Result;
use chrono::Utc;
use gpui::*;
use gpui::{InteractiveElement, Styled, StatefulInteractiveElement};
use screen_notes_animation::{clamp_animation_to_display, NoteAnimation};
use screen_notes_domain::{
    grouping::{group_for, group_order}, ApplicationSettings, Color, DateGroup, DisplayInfo, DockCorner,
    DrawingStroke, FolderId, HighlightRegion, NoteFolder, NoteId, NotePalette,
    Point as DocPoint, RichTextDocument, StrokeTool, StickyNote, TextStyle,
    TextStylePatch, WindowRect,
};
use screen_notes_platform::{
    cursor_position, dock_bounds_for, left_button_down, move_window,
    note_window_title, place_new_note, resize_and_move_window, set_always_on_top,
    start_window_drag, window_bounds,
};
use screen_notes_services::ScreenNotesService;
use screen_notes_storage::{Database, SaveState};
use std::collections::HashMap;
use std::ops::Range;
use std::sync::Mutex;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tool {
    Select,
    Highlighter,
    Marker,
    Eraser,
}

struct AppState {
    service: Mutex<ScreenNotesService>,
    note_windows: Mutex<HashMap<NoteId, WindowHandle<NoteView>>>,
    dock: Mutex<Option<WindowHandle<DockView>>>,
    basket: Mutex<Option<WindowHandle<BasketView>>>,
    board: Mutex<Option<WindowHandle<BoardView>>>,
    settings: Mutex<Option<WindowHandle<SettingsView>>>,
    folder_dialog: Mutex<Option<WindowHandle<FolderNameView>>>,
    current_tool: Mutex<Tool>,
    save_state: Mutex<SaveState>,
}

struct AppGlobal(Entity<AppState>);
impl Global for AppGlobal {}

fn state_update<R>(cx: &mut App, f: impl FnOnce(&mut AppState, &mut App) -> R) -> R {
    let state = cx.global::<AppGlobal>().0.clone();
    state.update(cx, |state, cx| f(state, cx))
}

/// Flush every open note before quitting so a debounced save cannot be lost.
fn quit_app(cx: &mut App) {
    let handles: Vec<WindowHandle<NoteView>> = state_update(cx, |state, _| {
        state.note_windows.lock().expect("windows").values().cloned().collect()
    });
    for handle in handles {
        let _ = handle.update(cx, |view, _, cx| view.persist(cx));
    }
    cx.quit();
}

/// Printable text for a key-down event. Windows reports "immutable" keys such
/// as space, tab and enter by name with `key_char: None`, so a text field that
/// only reads `key_char` silently drops every space. Map those back explicitly.
fn key_char_for(event: &KeyDownEvent) -> Option<String> {
    match event.keystroke.key.as_str() {
        "space" => Some(" ".to_string()),
        "tab" => Some(" ".to_string()),
        _ => event.keystroke.key_char.clone(),
    }
}

/// The modifier used for shortcuts: Ctrl on Windows and Linux, Command on
/// macOS. GPUI reports the two as separate flags, and users on each platform
/// expect the one their OS uses.
fn command_modifier(modifiers: &Modifiers) -> bool {
    #[cfg(target_os = "macos")]
    {
        modifiers.platform
    }
    #[cfg(not(target_os = "macos"))]
    {
        modifiers.control
    }
}

/// Applies native window geometry from a queued foreground task instead of
/// inside `render`. `SetWindowPos` sends `WM_SIZE`/`WM_MOVE` synchronously, and
/// GPUI's Windows backend answers them by calling back into `App` to publish
/// the new size. Called from inside `App::update` that callback fails with
/// "RefCell already borrowed": the native window changes, but GPUI's viewport
/// (and therefore the painted scene) keeps the old size, which is what left
/// half of the expanded dock transparent with clipped labels. A queued task
/// runs outside the update, so the size propagates normally.
fn queue_window_geometry(
    cx: &mut App,
    title: String,
    x: f32,
    y: f32,
    width: f32,
    height: f32,
) {
    cx.foreground_executor()
        .spawn(async move {
            resize_and_move_window(&title, x, y, width, height);
        })
        .detach();
}

/// GPUI works in logical pixels; Windows `GetSystemMetrics` returns physical
/// pixels. Always derive window bounds from GPUI's own display list so bounds
/// are not rejected as off-display.
fn app_display(cx: &App) -> DisplayInfo {
    let displays = cx.displays();
    if let Some(display) = displays.first() {
        let bounds = display.bounds();
        DisplayInfo {
            width: f32::from(bounds.size.width),
            height: f32::from(bounds.size.height),
            scale_factor: 1.0,
        }
    } else {
        screen_notes_platform::primary_display()
    }
}

/// Small target region around the Blackboard button in the dock, used as the
/// minimize destination. Minimized notes live in the board, so the card must
/// land exactly on that icon rather than on the whole dock column.
fn board_icon_bounds(dock: WindowRect) -> WindowRect {
    let content_height = 3.0 * 44.0 + 2.0 * 8.0 + 16.0;
    let start_y = dock.y + (dock.height - content_height).max(0.0) / 2.0 + 8.0;
    // Blackboard is the second button in the compact dock.
    let center_y = start_y + 22.0 + 1.0 * 52.0;
    WindowRect::new(
        dock.x + dock.width / 2.0 - 14.0,
        center_y - 14.0,
        28.0,
        28.0,
    )
}

fn window_options(bounds: WindowRect, title: String, popup: bool) -> WindowOptions {
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(Bounds {
            origin: point(px(bounds.x), px(bounds.y)),
            size: size(px(bounds.width), px(bounds.height)),
        })),
        titlebar: Some(TitlebarOptions {
            // Hide the OS chrome: the card paints its own header and controls.
            // The window title is still set so Win32 pin/move can find it.
            title: Some(title.into()),
            appears_transparent: true,
            ..Default::default()
        }),
        kind: if popup { WindowKind::PopUp } else { WindowKind::Normal },
        is_movable: true,
        is_resizable: true,
        is_minimizable: false,
        // NOTE: no global minimum here. It applies to every window created
        // through this helper, including the compact 64 px dock, which Windows
        // then silently widened to 280 px while GPUI kept laying it out at
        // 64 px. The result was a blank white strip and a minimize animation
        // aimed at the wrong x. Note cards enforce their floor in
        // `advance_resize`, which leaves the minimize animation free to shrink
        // below the interactive minimum.
        ..Default::default()
    }
}

impl AppState {
    fn new(service: ScreenNotesService) -> Self {
        Self {
            service: Mutex::new(service),
            note_windows: Mutex::new(HashMap::new()),
            dock: Mutex::new(None),
            basket: Mutex::new(None),
            board: Mutex::new(None),
            settings: Mutex::new(None),
            folder_dialog: Mutex::new(None),
            current_tool: Mutex::new(Tool::Select),
            save_state: Mutex::new(SaveState::Saved),
        }
    }

    fn create_note(&mut self, cx: &mut App) {
        let note = {
            let mut service = self.service.lock().expect("service lock");
            let notes = service.list_notes().unwrap_or_default();
            let count = notes.len();
            let display = app_display(cx);
            let mut note = match service.create_note(place_new_note(count, &display)) {
                Ok(note) => note,
                Err(error) => {
                    eprintln!("create note failed: {error}");
                    return;
                }
            };
            // Cycle through the pastel card colours in the design reference.
            let palette = NotePalette::all();
            note.appearance.background = palette[count % palette.len()];
            if let Err(error) = service.queue_change(&note) {
                eprintln!("save note colour failed: {error}");
            }
            note
        };
        let created_id = note.id;
        self.open_note(note, cx);
        self.focus_note(created_id, cx);
        self.refresh_board(cx);
    }

    fn open_note(&mut self, note: StickyNote, cx: &mut App) {
        let id = note.id;
        let title = note_window_title(&id.to_string());
        let options = window_options(note.window.bounds, title.clone(), note.behavior.pinned);
        let view_note = note.clone();
        let view_settings = self.settings_copy();
        let view_folders = self.service.lock().expect("service").list_folders().unwrap_or_default();
        let view_tool = *self.current_tool.lock().expect("tool lock");
        match cx.open_window(options, move |_, cx| {
            cx.new(|cx| NoteView::new(view_note, view_settings, view_folders, view_tool, cx))
        }) {
            Ok(handle) => {
                self.note_windows.lock().expect("windows lock").insert(id, handle);
                screen_notes_platform::make_card_window(&title);
            }
            Err(error) => eprintln!("open note window failed: {error}"),
        }
        if note.behavior.pinned {
            set_always_on_top(&title, true);
        }
    }

    fn refresh_board(&mut self, cx: &mut App) {
        let (notes, folders) = {
            let service = self.service.lock().expect("service lock");
            (
                service.list_notes().unwrap_or_default(),
                service.list_folders().unwrap_or_default(),
            )
        };
        if let Some(handle) = self.board.lock().expect("board lock").clone() {
            let _ = handle.update(cx, |view, _, cx| view.set_data(notes, folders, cx));
        }
    }

    fn focus_note(&mut self, id: NoteId, cx: &mut App) {
        if let Some(handle) = self.note_windows.lock().expect("windows lock").get(&id).cloned() {
            let _ = handle.update(cx, |view, window, _| {
                window.activate_window();
                window.focus(&view.focus_handle);
            });
        }
    }

    fn close_note_window(&mut self, id: NoteId) {
        self.note_windows.lock().expect("windows lock").remove(&id);
    }

    fn minimize_note(&mut self, id: NoteId, cx: &mut App) {
        let display = app_display(cx);
        let settings = self.settings_copy();
        let board_icon = dock_bounds_for(&display, settings.dock_offset_px, settings.dock_corner);
        let updated = {
            let mut service = self.service.lock().expect("service lock");
            match service.minimize_note(id, board_icon) {
                Ok(note) => note,
                Err(error) => {
                    eprintln!("minimize failed: {error}");
                    return;
                }
            }
        };
        if updated.is_some() {
            set_always_on_top(&note_window_title(&id.to_string()), false);
            // The defer callback owns the live window and removes it; this
            // method only commits state and drops the registry handle.
            let _ = self.note_windows.lock().expect("windows lock").remove(&id);
            self.refresh_board(cx);
        }
    }

    fn restore_note(&mut self, id: NoteId, cx: &mut App) {
        let display = app_display(cx);
        let restored = {
            let mut service = self.service.lock().expect("service lock");
            match service.restore_note(id, &display) {
                Ok(note) => note,
                Err(error) => {
                    eprintln!("restore failed: {error}");
                    return;
                }
            }
        };
        if let Some(note) = restored {
            let id = note.id;
            self.open_note(note, cx);
            self.focus_note(id, cx);
        }
    }

    fn toggle_pin(&mut self, id: NoteId) {
        let mut service = self.service.lock().expect("service lock");
        if let Ok(Some(pinned)) = service.toggle_pin(id) {
            set_always_on_top(&note_window_title(&id.to_string()), pinned);
        }
    }

    fn settings_copy(&self) -> ApplicationSettings {
        self.service.lock().expect("service lock").settings().clone()
    }

    fn basket_count(&self) -> usize {
        self.service
            .lock()
            .expect("service lock")
            .basket_notes()
            .map(|notes| notes.len())
            .unwrap_or(0)
    }

    fn open_dock(&mut self, cx: &mut App) {
        // Exactly one dock per launch. If it already exists, focus it instead
        // of opening a second white dock on top of the first one.
        if let Some(handle) = self.dock.lock().expect("dock lock").clone() {
            let _ = handle.update(cx, |_, window, _| window.activate_window());
            set_always_on_top(screen_notes_platform::dock_window_title(), true);
            return;
        }
        let settings = self.settings_copy();
        let bounds = dock_bounds_for(&app_display(cx), settings.dock_offset_px, settings.dock_corner);
        let options = window_options(bounds, screen_notes_platform::dock_window_title().to_string(), true);
        let corner = settings.dock_corner;
        let offset = settings.dock_offset_px;
        match cx.open_window(options, move |_, cx| cx.new(|_| DockView::new(corner, offset))) {
            Ok(handle) => {
                *self.dock.lock().expect("dock lock") = Some(handle);
                screen_notes_platform::make_card_window(screen_notes_platform::dock_window_title());
                set_always_on_top(screen_notes_platform::dock_window_title(), true);
            }
            Err(error) => eprintln!("open dock failed: {error}"),
        }
    }

    /// Applies the chosen dock corner immediately, without any dragging.
    fn apply_dock_position(&mut self, cx: &mut App) {
        let settings = self.settings_copy();
        let bounds = dock_bounds_for(&app_display(cx), settings.dock_offset_px, settings.dock_corner);
        if let Some(handle) = self.dock.lock().expect("dock lock").clone() {
            let title = screen_notes_platform::dock_window_title().to_string();
            let corner = settings.dock_corner;
            let offset = settings.dock_offset_px;
            let _ = handle.update(cx, |view, window, cx| {
                view.set_position(corner, offset, cx);
                window.resize(size(px(bounds.width), px(bounds.height)));
            });
            move_window(&title, bounds.x, bounds.y);
        }
    }

    fn toggle_basket(&mut self, cx: &mut App) {
        let existing = self.basket.lock().expect("basket lock").clone();
        if let Some(handle) = existing {
            let _ = handle.update(cx, |_, window, _| window.remove_window());
            *self.basket.lock().expect("basket lock") = None;
            return;
        }
        let display = app_display(cx);
        let bounds = WindowRect::new(
            display.width - 340.0,
            display.height - 420.0,
            300.0,
            360.0,
        );
        let options = window_options(bounds, "Screen Notes Basket".to_string(), true);
        let notes = self
            .service
            .lock()
            .expect("service")
            .basket_notes()
            .unwrap_or_default();
        match cx.open_window(options, move |_, cx| cx.new(|cx| BasketView::new(notes, cx))) {
            Ok(handle) => {
                *self.basket.lock().expect("basket lock") = Some(handle);
                screen_notes_platform::make_card_window("Screen Notes Basket");
            }
            Err(error) => eprintln!("open basket failed: {error}"),
        }
    }

    fn toggle_board(&mut self, cx: &mut App) {
        let existing = self.board.lock().expect("board lock").clone();
        if let Some(handle) = existing {
            let _ = handle.update(cx, |_, window, _| window.remove_window());
            *self.board.lock().expect("board lock") = None;
            return;
        }
        let options = window_options(
            WindowRect::new(160.0, 100.0, 940.0, 620.0),
            "Screen Notes Board".to_string(),
            false,
        );
        let (notes, folders) = {
            let service = self.service.lock().expect("service");
            (
                service.list_notes().unwrap_or_default(),
                service.list_folders().unwrap_or_default(),
            )
        };
        match cx.open_window(options, move |_, cx| cx.new(|cx| BoardView::new(notes, folders, cx))) {
            Ok(handle) => {
                *self.board.lock().expect("board lock") = Some(handle);
                screen_notes_platform::make_card_window("Screen Notes Board");
            }
            Err(error) => eprintln!("open board failed: {error}"),
        }
    }

    fn toggle_settings(&mut self, cx: &mut App) {
        let existing = self.settings.lock().expect("settings lock").take();
        if let Some(handle) = existing {
            if handle.update(cx, |_, window, _| window.remove_window()).is_ok() {
                return;
            }
        }
        let options = window_options(
            WindowRect::new(420.0, 80.0, 460.0, 700.0),
            "Screen Notes Settings".to_string(),
            true,
        );
        let settings = self.settings_copy();
        match cx.open_window(options, move |_, cx| cx.new(|_| SettingsView::new(settings))) {
            Ok(handle) => {
                *self.settings.lock().expect("settings lock") = Some(handle);
                screen_notes_platform::make_card_window("Screen Notes Settings");
            }
            Err(error) => eprintln!("open settings failed: {error}"),
        }
    }

    fn open_folder_dialog(&mut self, cx: &mut App) {
        if self.folder_dialog.lock().expect("folder dialog").is_some() {
            return;
        }
        let options = window_options(
            WindowRect::new(620.0, 300.0, 360.0, 180.0),
            "Screen Notes New Folder".to_string(),
            true,
        );
        match cx.open_window(options, |_, cx| cx.new(|cx| FolderNameView::new(cx))) {
            Ok(handle) => {
                *self.folder_dialog.lock().expect("folder dialog") = Some(handle);
                screen_notes_platform::make_card_window("Screen Notes New Folder");
            }
            Err(error) => eprintln!("open folder dialog failed: {error}"),
        }
    }

    fn open_rename_folder_dialog(&mut self, folder: NoteFolder, cx: &mut App) {
        if self.folder_dialog.lock().expect("folder dialog").is_some() {
            return;
        }
        let options = window_options(
            WindowRect::new(620.0, 300.0, 360.0, 180.0),
            "Screen Notes Rename Folder".to_string(),
            true,
        );
        match cx.open_window(options, move |_, cx| cx.new(|cx| FolderNameView::for_folder(folder, cx))) {
            Ok(handle) => {
                *self.folder_dialog.lock().expect("folder dialog") = Some(handle);
                screen_notes_platform::make_card_window("Screen Notes Rename Folder");
            }
            Err(error) => eprintln!("open rename folder dialog failed: {error}"),
        }
    }

    fn set_tool(&mut self, tool: Tool) {
        *self.current_tool.lock().expect("tool lock") = tool;
    }

    fn tool(&self) -> Tool {
        *self.current_tool.lock().expect("tool lock")
    }

}

// ---------------------------------------------------------------------------
// Dock
// ---------------------------------------------------------------------------

struct DockView {
    hovered: Option<usize>,
    corner: DockCorner,
    offset: f32,
    expand_progress: f32,
    expand_from: f32,
    expand_target: f32,
    expand_start: Option<Instant>,
    collapse_task: Option<Task<()>>,
    topmost_applied: bool,
}

impl DockView {
    fn new(corner: DockCorner, offset: f32) -> Self {
        Self {
            hovered: None,
            corner,
            offset,
            expand_progress: 0.0,
            expand_from: 0.0,
            expand_target: 0.0,
            expand_start: None,
            collapse_task: None,
            topmost_applied: false,
        }
    }

    fn set_position(&mut self, corner: DockCorner, offset: f32, cx: &mut Context<Self>) {
        self.corner = corner;
        self.offset = offset;
        // The caller shrinks the native window back to the compact size. If
        // the dock was mid-expansion the layout would keep drawing labelled
        // buttons inside a narrow window, clipping them, until the pointer
        // happened to hover it again. Snap the animation state to collapsed.
        self.expand_progress = 0.0;
        self.expand_from = 0.0;
        self.expand_target = 0.0;
        self.expand_start = None;
        self.hovered = None;
        self.collapse_task = None;
        cx.notify();
    }

    fn button(
        &mut self,
        icon: &'static str,
        label: &'static str,
        index: usize,
        cx: &mut Context<Self>,
        action: impl Fn(&mut App) + 'static,
    ) -> impl IntoElement {
        let progress = self.expand_progress;
        let mut element = div()
            .w(px(44.0 + 88.0 * progress))
            .h(px(44.0))
            .flex()
            .items_center()
            .justify_center()
            .overflow_hidden()
            .rounded(px(10.0))
            .bg(rgb(0xF1F1EE))
            .cursor_pointer()
            .hover(|style| style.bg(rgb(0xE3E7E1)))
            .child(
                svg()
                    .path(icons::icon_path(icon, "dark"))
                    .w(px(20.0))
                    .h(px(20.0))
                    .flex_shrink_0()
                    .text_color(rgb(0x3C4043)),
            );
        if progress > 0.01 {
            element = element.gap_2().child(
                div()
                    .text_sm()
                    .whitespace_nowrap()
                    .opacity(progress)
                    .text_color(rgb(0x25292E))
                    .child(label.to_string()),
            );
        }
        element
            .id(SharedString::from(format!("dock-{}", icon)))
            .on_click(move |_, _, cx| action(cx))
            .on_hover(cx.listener(move |view, hovering: &bool, _, cx| {
                if *hovering {
                    // Entering any button cancels a pending collapse, so
                    // moving down the dock never oscillates the width.
                    view.collapse_task = None;
                    let was_expanded = view.hovered.is_some();
                    view.hovered = Some(index);
                    if !was_expanded {
                        view.set_expanded(true, cx);
                    }
                } else {
                    view.collapse_task = None;
                    view.collapse_task = Some(cx.spawn(async move |this, cx| {
                        cx.background_executor()
                            .timer(Duration::from_millis(180))
                            .await;
                        let _ = this.update(cx, |view: &mut DockView, cx| {
                            // Only collapse when the pointer has really left
                            // the dock. Resize-driven hover blips must not
                            // toggle the expansion state.
                            let title = screen_notes_platform::dock_window_title();
                            let inside = window_bounds(title)
                                .map(|b| {
                                    let (x, y) = cursor_position(title);
                                    x >= b.x && x <= b.x + b.width && y >= b.y && y <= b.y + b.height
                                })
                                .unwrap_or(false);
                            if !inside {
                                view.hovered = None;
                                view.set_expanded(false, cx);
                            }
                        });
                    }));
                }
                cx.notify();
            }))
    }

    fn set_expanded(&mut self, expanded: bool, cx: &mut Context<Self>) {
        let target = if expanded { 1.0 } else { 0.0 };
        // Repeated hover events must not restart an in-flight transition:
        // that is what makes the dock look like it is stuttering.
        if (self.expand_target - target).abs() < f32::EPSILON {
            return;
        }
        self.expand_from = self.expand_progress;
        self.expand_target = target;
        self.expand_start = Some(Instant::now());
        cx.notify();
    }

    /// Eases the native dock width between compact and labelled states.
    /// Smoothstep has zero velocity at both ends, so expanding and collapsing
    /// read as one continuous motion instead of a snap followed by a drift.
    fn advance_expansion(&mut self, window: &mut Window, cx: &mut App) {
        let Some(start) = self.expand_start else {
            return;
        };
        let t = (start.elapsed().as_secs_f32() / 0.30).clamp(0.0, 1.0);
        let eased = t * t * (3.0 - 2.0 * t);
        self.expand_progress = self.expand_from + (self.expand_target - self.expand_from) * eased;
        let width = 64.0 + 92.0 * self.expand_progress;
        let display = app_display(cx);
        let height = 180.0f32.min(display.height - 48.0);
        let (x, y) = match self.corner {
            DockCorner::TopLeft => (self.offset, self.offset),
            DockCorner::TopRight => (display.width - width - self.offset, self.offset),
            DockCorner::BottomLeft => (self.offset, display.height - height - self.offset),
            DockCorner::BottomRight => (display.width - width - self.offset, display.height - height - self.offset),
            DockCorner::RightCenter => (display.width - width - self.offset, (display.height - height) / 2.0),
        };
        // Queued, not applied inline: resizing the native window inside
        // `render` breaks GPUI's size bookkeeping. See
        // `queue_window_geometry`.
        queue_window_geometry(
            cx,
            screen_notes_platform::dock_window_title().to_string(),
            x,
            y,
            width,
            height,
        );
        if t < 1.0 {
            window.request_animation_frame();
        } else {
            self.expand_progress = self.expand_target;
            self.expand_start = None;
        }
    }
}

impl Render for DockView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.advance_expansion(window, cx);
        if !self.topmost_applied {
            self.topmost_applied = true;
            window.defer(cx, |_, _| {
                set_always_on_top(screen_notes_platform::dock_window_title(), true);
            });
        }

        div()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_2()
            .p_2()
            .relative()
            .bg(rgb(0xF7F7F4))
            .border_1()
            .border_color(rgb(0xDEDFDA))
            .child(self.button("plus", "New note", 0, cx, |cx| {
                state_update(cx, |state, cx| state.create_note(cx));
            }))
            .child(self.button("grid", "Blackboard", 1, cx, |cx| {
                state_update(cx, |state, cx| state.toggle_board(cx));
            }))
            .child(self.button("settings", "Settings", 2, cx, |cx| {
                state_update(cx, |state, cx| state.toggle_settings(cx));
            }))
            // Small quit affordance in the dock corner. It closes the whole
            // application, not just the dock window.
            .child(
                div()
                    .absolute()
                    .top(px(2.0))
                    .right(px(2.0))
                    .w(px(18.0))
                    .h(px(18.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded_full()
                    .cursor_pointer()
                    .hover(|style| style.bg(rgb(0xF3D9D9)))
                    .id("dock-quit")
                    .on_click(cx.listener(|_, _, _, cx| quit_app(cx)))
                    .child(
                        svg()
                            .path(icons::icon_path("close", "muted"))
                            .w(px(10.0))
                            .h(px(10.0))
                            .text_color(rgb(0x6E6A7A)),
                    ),
            )
    }
}

// ---------------------------------------------------------------------------
// Note window
// ---------------------------------------------------------------------------

#[derive(Clone, Copy)]
struct ResizeGesture {
    cursor: (f32, f32),
    size: (f32, f32),
}

/// A window move that is driven from the render loop. Unlike a native
/// WM_NCLBUTTONDOWN drag it does not enter a modal loop, so the app keeps
/// painting and a press that never moves stays a normal click (which is what
/// lets the title editor open on click but still drag when the pointer moves).
#[derive(Clone, Copy)]
struct MoveGesture {
    cursor: (f32, f32),
    origin: (f32, f32),
    size: (f32, f32),
    moved: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ScrollAxis {
    Vertical,
    Horizontal,
}

/// Drag of a scrollbar thumb. Offsets are recomputed from the pointer delta
/// and the thumb's original offset, so a fast drag cannot drift.
#[derive(Clone, Copy)]
struct ScrollDrag {
    axis: ScrollAxis,
    start: f32,
    start_scroll: f32,
    /// Pixels of thumb travel available, and the scroll range that maps to it.
    travel: f32,
    max_scroll: f32,
}

/// The laid-out text of one flow, kept so pointer positions can be resolved to
/// caret offsets. GPUI's own hover callback reports the glyph *under* the
/// pointer, which is why the last word of a drag used to stay unselected.
struct FlowLayout {
    doc_start: usize,
    prefix_chars: usize,
    text: String,
    layout: gpui::TextLayout,
}

impl FlowLayout {
    /// Global document offset for a byte offset inside this flow's text. The
    /// synthetic list prefix ("• ") covers no document characters.
    fn caret_from_byte(&self, byte: usize) -> usize {
        let byte = byte.min(self.text.len());
        let mut end = byte;
        while end > 0 && !self.text.is_char_boundary(end) {
            end -= 1;
        }
        let local = self.text[..end].chars().count();
        self.doc_start + local.saturating_sub(self.prefix_chars)
    }

    /// Nearest caret boundary to `x` for the glyph starting at `byte`. The
    /// layout knows where the next glyph begins, so the pointer rounds to
    /// whichever side of the glyph it is on instead of always rounding down.
    fn nearest_caret(&self, byte: usize, x: f32) -> usize {
        let Some(next) = self
            .text
            .get(byte..)
            .and_then(|rest| rest.chars().next())
            .map(|ch| byte + ch.len_utf8())
        else {
            return self.caret_from_byte(byte);
        };
        let start = self.layout.position_for_index(byte);
        let end = self.layout.position_for_index(next);
        match (start, end) {
            (Some(start), Some(end)) if (end.y - start.y).abs() < px(0.5) && end.x > start.x => {
                if x >= f32::from(start.x + (end.x - start.x) * 0.5) {
                    self.caret_from_byte(next)
                } else {
                    self.caret_from_byte(byte)
                }
            }
            (Some(start), _) => {
                if x > f32::from(start.x) {
                    self.caret_from_byte(next)
                } else {
                    self.caret_from_byte(byte)
                }
            }
            _ => self.caret_from_byte(byte),
        }
    }
}

struct NoteView {
    id: NoteId,
    focus_handle: FocusHandle,
    title: String,
    document: RichTextDocument,
    strokes: Vec<DrawingStroke>,
    highlights: Vec<HighlightRegion>,
    current_stroke: Vec<DocPoint>,
    drawing: bool,
    tool: Tool,
    color: Color,
    background: Color,
    scroll: f32,
    /// Horizontal pan. Kept in memory only: a note reopens at the first
    /// column, which is what you want when reading it again.
    scroll_x: f32,
    /// Active scrollbar drag, if any.
    scroll_drag: Option<ScrollDrag>,
    pinned: bool,
    selection: std::ops::Range<usize>,
    undo: Vec<RichTextDocument>,
    redo: Vec<RichTextDocument>,
    animation: Option<NoteAnimation>,
    animation_start: Option<Instant>,
    minimize_done: bool,
    /// The insertion point blinks while the editor owns focus.
    caret_visible: bool,
    /// Style used for text typed when nothing is selected.
    pending_style: TextStyle,
    stroke_width: f32,
    highlight_width: f32,
    stroke_opacity: f32,
    /// True once a held stroke has been snapped to a straight line.
    straighten_current: bool,
    last_move: Option<Instant>,
    save_task: Option<Task<()>>,
    hover_index: usize,
    selecting: bool,
    selection_anchor: usize,
    /// Title editing is a lightweight in-place editor in the card header.
    editing_title: bool,
    title_buffer: String,
    /// The title editor owns keys only while this handle is focused.
    title_focus: FocusHandle,
    /// Set when the eraser removed part of a stroke during this gesture.
    erased_any: bool,
    folders: Vec<NoteFolder>,
    folder_label: String,
    resizing: Option<ResizeGesture>,
    /// Active header drag, if any.
    moving: Option<MoveGesture>,
    /// When the last real window drag happened. A title click immediately
    /// following a drag must not open the editor.
    last_drag_at: Option<Instant>,
    /// Laid-out text flows from the last painted frame, used for caret
    /// hit-testing and for real content sizes in the scrollbars.
    flow_layouts: Vec<FlowLayout>,
}

impl NoteView {
    fn new(note: StickyNote, settings: ApplicationSettings, folders: Vec<NoteFolder>, tool: Tool, cx: &mut Context<Self>) -> Self {
        let mut pending_style = TextStyle::default();
        pending_style.font_size = settings.default_font_size;
        let title = note.title.clone().unwrap_or_else(|| "Untitled note".to_string());
        let folder_label = note
            .organization
            .folder
            .and_then(|id| folders.iter().find(|folder| folder.id == id).map(|folder| folder.name.clone()))
            .unwrap_or_else(|| "Unfiled".to_string());
        let mut view = Self {
            id: note.id,
            focus_handle: cx.focus_handle(),
            title,
            document: note.document.clone(),
            strokes: note.strokes.clone(),
            highlights: note.highlights.clone(),
            current_stroke: Vec::new(),
            drawing: false,
            tool,
            color: NotePalette::INK,
            background: note.appearance.background,
            scroll: note.presentation.scroll_offset,
            scroll_x: 0.0,
            scroll_drag: None,
            pinned: note.behavior.pinned,
            selection: 0..0,
            undo: Vec::new(),
            redo: Vec::new(),
            animation: None,
            animation_start: None,
            minimize_done: false,
            caret_visible: true,
            pending_style,
            stroke_width: settings.marker_width,
            highlight_width: settings.highlighter_width,
            stroke_opacity: settings.stroke_opacity,
            straighten_current: false,
            last_move: None,
            save_task: None,
            hover_index: 0,
            selecting: false,
            selection_anchor: 0,
            editing_title: false,
            title_buffer: String::new(),
            title_focus: cx.focus_handle(),
            erased_any: false,
            folders,
            folder_label,
            resizing: None,
            moving: None,
            last_drag_at: None,
            flow_layouts: Vec::new(),
        };
        view.start_caret_blink(cx);
        view
    }

    /// A gentle 550 ms blink, driven by a weak reference so closing a note
    /// releases the task automatically.
    fn start_caret_blink(&mut self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(550))
                    .await;
                let alive = this
                    .update(cx, |view, cx| {
                        view.caret_visible = !view.caret_visible;
                        cx.notify();
                    })
                    .is_ok();
                if !alive {
                    break;
                }
            }
        })
        .detach();
    }

    /// Coalesce high-frequency edits into one database write.
    fn schedule_persist(&mut self, cx: &mut Context<Self>) {
        self.save_task = None;
        self.save_task = Some(cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(320))
                .await;
            let _ = this.update(cx, |view, cx| view.persist(cx));
        }));
    }

    /// Called by the interactive text segments as the pointer crosses glyphs.
    fn hover_at(&mut self, index: usize, cx: &mut Context<Self>) {
        let len = self.document.len();
        let index = index.min(len);
        self.hover_index = index;
        // While not dragging, the hovered index only matters for the next
        // click. Redrawing on every glyph crossed would make dragging feel
        // sluggish, so only repaint when the selection actually changes.
        if self.selecting && self.tool == Tool::Select {
            let (a, b) = (self.selection_anchor.min(index), self.selection_anchor.max(index));
            self.selection = a..b;
            cx.notify();
        }
    }

    /// Style that typing should inherit. With a selection this is the style of
    /// its first character; with a collapsed caret it is the style of the
    /// character just before it, which is what word processors do.
    fn style_at_caret(&self) -> TextStyle {
        let start = self.selection.start.min(self.document.len());
        let end = self.selection.end.min(self.document.len());
        let probe = if start < end { start } else { start.saturating_sub(1) };
        let mut cursor = 0usize;
        for run in &self.document.runs {
            let run_end = cursor + run.text.chars().count();
            if probe < run_end {
                return run.style.clone();
            }
            cursor = run_end;
        }
        self.pending_style.clone()
    }

    /// Keep the "next typed text" style in step with where the caret landed.
    /// Without this, typing inside a bold word silently falls back to the
    /// style that was active when the note opened.
    fn sync_pending_style(&mut self) {
        self.pending_style = self.style_at_caret();
    }

    /// Grow or shrink the selected text (or the next typed text) in 2 px
    /// steps, clamped to a readable range.
    fn bump_font_size(&mut self, delta: f32, cx: &mut Context<Self>) {
        let current = self.style_at_caret().font_size;
        let next = (current + delta).clamp(9.0, 48.0);
        if (next - current).abs() < f32::EPSILON {
            return;
        }
        if self.selection.start != self.selection.end {
            self.document.apply_style(
                self.selection.clone(),
                &TextStylePatch { font_size: Some(next), ..Default::default() },
            );
        }
        self.pending_style.font_size = next;
        self.schedule_persist(cx);
        cx.notify();
    }

    /// Toggle a formatting flag. With a selection it changes that range; with
    /// no selection it changes the style used for subsequently typed text.
    fn toggle_text_style(&mut self, patch: TextStylePatch, cx: &mut Context<Self>) {
        let current = self.style_at_caret();
        let mut patch = patch;
        if patch.bold.is_some() {
            patch.bold = Some(!current.bold);
            self.pending_style.bold = !current.bold;
        }
        if patch.italic.is_some() {
            patch.italic = Some(!current.italic);
            self.pending_style.italic = !current.italic;
        }
        if patch.underline.is_some() {
            patch.underline = Some(!current.underline);
            self.pending_style.underline = !current.underline;
        }
        if patch.highlight.is_some() {
            patch.highlight = Some(if current.highlight.is_some() {
                None
            } else {
                Some(NotePalette::HIGHLIGHT)
            });
            self.pending_style.highlight = patch.highlight.flatten();
        }
        if self.selection.start != self.selection.end {
            self.document.apply_style(self.selection.clone(), &patch);
        }
        self.schedule_persist(cx);
        cx.notify();
    }

    /// If the pointer is held still for one second mid-stroke, snap the
    /// freehand path to a straight line between its endpoints. Applies to
    /// both the marker and the highlighter.
    fn watch_straighten(&mut self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(120))
                    .await;
                let mut stop = false;
                let alive = this
                    .update(cx, |view, cx| {
                        if !view.drawing {
                            stop = true;
                            return;
                        }
                        let held = view
                            .last_move
                            .map(|at| at.elapsed() >= Duration::from_millis(1000))
                            .unwrap_or(false);
                        if held && !view.straighten_current {
                            view.straighten_current = true;
                            cx.notify();
                        }
                    })
                    .is_ok();
                if !alive || stop {
                    break;
                }
            }
        })
        .detach();
    }

    /// Starts tracking a header drag. The actual movement happens in
    /// `advance_move`, which keeps the press a normal click until the pointer
    /// has moved a few pixels.
    fn begin_move(&mut self, cx: &mut Context<Self>) {
        let title = note_window_title(&self.id.to_string());
        let Some(bounds) = window_bounds(&title) else {
            return;
        };
        self.moving = Some(MoveGesture {
            cursor: cursor_position(&title),
            origin: (bounds.x, bounds.y),
            size: (bounds.width, bounds.height),
            moved: false,
        });
        cx.notify();
    }

    /// Moves the window toward the cursor while the primary button is held.
    /// Recomputed from the gesture's origin every frame, so a fast drag cannot
    /// accumulate rounding drift.
    fn advance_move(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(gesture) = self.moving else {
            return;
        };
        let title = note_window_title(&self.id.to_string());
        if !left_button_down() {
            self.moving = None;
            if gesture.moved {
                if let Some(bounds) = window_bounds(&title) {
                    self.apply_native_bounds(bounds, cx);
                }
            }
            return;
        }
        let cursor = cursor_position(&title);
        let dx = cursor.0 - gesture.cursor.0;
        let dy = cursor.1 - gesture.cursor.1;
        if !gesture.moved && dx.abs() + dy.abs() < 3.0 {
            // Still a press, not a drag. Keep frames coming so the gesture
            // starts the instant the pointer moves.
            window.request_animation_frame();
            return;
        }
        if !gesture.moved {
            self.moving = Some(MoveGesture { moved: true, ..gesture });
            // A drag must not be mistaken for a click on the title.
            self.last_drag_at = Some(Instant::now());
        } else {
            self.last_drag_at = Some(Instant::now());
        }
        let display = app_display(cx);
        // Keep the card fully on screen: the header must always remain
        // reachable, even when the pointer is pushed past an edge.
        let max_x = (display.width - gesture.size.0).max(0.0);
        let max_y = (display.height - gesture.size.1).max(0.0);
        let x = (gesture.origin.0 + dx).clamp(0.0, max_x);
        let y = (gesture.origin.1 + dy).clamp(0.0, max_y);
        move_window(&title, x, y);
        window.request_animation_frame();
    }

    fn begin_resize(&mut self, cx: &mut Context<Self>) {
        let title = note_window_title(&self.id.to_string());
        let size = window_bounds(&title)
            .map(|bounds| (bounds.width, bounds.height))
            .unwrap_or_else(|| {
                state_update(cx, |state, _| {
                    state
                        .service
                        .lock()
                        .expect("service")
                        .get_note(self.id)
                        .ok()
                        .flatten()
                        .map(|note| (note.window.bounds.width, note.window.bounds.height))
                        .unwrap_or((320.0, 260.0))
                })
            });
        self.resizing = Some(ResizeGesture {
            cursor: cursor_position(&title),
            size,
        });
    }

    /// Drives the resize gesture from the render loop, so the pointer can
    /// leave the small grip without stopping the resize.
    fn advance_resize(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(gesture) = self.resizing else {
            return;
        };
        if !left_button_down() {
            self.resizing = None;
            if let Some(bounds) = window_bounds(&note_window_title(&self.id.to_string())) {
                self.apply_native_bounds(bounds, cx);
            }
            return;
        }
        let cursor = cursor_position(&note_window_title(&self.id.to_string()));
        let display = app_display(cx);
        // Below roughly 300x240 the header buttons and the tool strip start
        // to collide, so enforce that as the floor instead of letting the
        // layout squash arbitrarily.
        let width = (gesture.size.0 + cursor.0 - gesture.cursor.0)
            .clamp(300.0, (display.width - 24.0).max(300.0));
        let height = (gesture.size.1 + cursor.1 - gesture.cursor.1)
            .clamp(240.0, (display.height - 24.0).max(240.0));
        window.resize(size(px(width), px(height)));
        window.request_animation_frame();
    }

    fn apply_native_bounds(&mut self, bounds: WindowRect, cx: &mut App) {
        state_update(cx, |state, _| {
            let _ = state.service.lock().expect("service").set_note_bounds(self.id, bounds);
        });
    }

    fn commit_title(&mut self, cx: &mut Context<Self>) {
        let title = self.title_buffer.trim().to_string();
        let next = if title.is_empty() { "Untitled note".to_string() } else { title };
        self.title = next.clone();
        self.editing_title = false;
        state_update(cx, |state, _| {
            let _ = state.service.lock().expect("service").rename_note(self.id, Some(next));
        });
        cx.notify();
    }

    fn close_note(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let id = self.id;
        if self.editing_title {
            self.commit_title(cx);
        }
        self.persist(cx);
        // Finish the click before destroying the window; removing it inline
        // can swallow the click and leave the card on screen.
        window.defer(cx, move |window, cx| {
            state_update(cx, |state, _| state.close_note_window(id));
            window.remove_window();
        });
    }

    fn cycle_folder(&mut self, cx: &mut Context<Self>) {
        let current = state_update(cx, |state, _| {
            state.service.lock().expect("service").get_note(self.id).ok().flatten()
                .and_then(|note| note.organization.folder)
        });
        let next = match current {
            None => self.folders.first().map(|folder| folder.id),
            Some(id) => {
                let position = self.folders.iter().position(|folder| folder.id == id);
                match position {
                    Some(index) if index + 1 < self.folders.len() => Some(self.folders[index + 1].id),
                    _ => None,
                }
            }
        };
        self.folder_label = next
            .and_then(|id| self.folders.iter().find(|folder| folder.id == id))
            .map(|folder| folder.name.clone())
            .unwrap_or_else(|| "Unfiled".to_string());
        state_update(cx, |state, cx| {
            let _ = state.service.lock().expect("service").assign_folder(self.id, next);
            state.refresh_board(cx);
        });
        cx.notify();
    }

    fn persist(&mut self, cx: &mut App) {
        state_update(cx, |state, _| {
            let mut service = state.service.lock().expect("service lock");
            if let Ok(Some(mut note)) = service.get_note(self.id) {
                note.title = Some(self.title.clone());
                note.document = self.document.clone();
                note.strokes = self.strokes.clone();
                note.highlights = self.highlights.clone();
                note.presentation.scroll_offset = self.scroll;
                note.behavior.pinned = self.pinned;
                note.touch();
                if service.queue_change(&note).is_ok() {
                    *state.save_state.lock().expect("save lock") = SaveState::Saved;
                } else {
                    *state.save_state.lock().expect("save lock") = SaveState::Failed;
                }
            }
        });
    }

    fn record_undo(&mut self) {
        self.undo.push(self.document.clone());
        if self.undo.len() > 100 {
            self.undo.remove(0);
        }
        self.redo.clear();
    }

    /// Removes every stroke (and highlight) touched by the eraser. Returns
    /// true when anything changed so persistence can be deferred to mouse-up.
    fn erase_at(&mut self, at: DocPoint, radius: f32) -> bool {
        let mut changed = false;
        let mut remaining = Vec::with_capacity(self.strokes.len());
        for stroke in &self.strokes {
            if let Some(segments) = stroke.erase(at, radius) {
                changed = true;
                remaining.extend(segments);
            } else {
                remaining.push(stroke.clone());
            }
        }
        self.strokes = remaining;
        let before = self.highlights.len();
        self.highlights.retain(|region| !region.rect.contains(at.x, at.y));
        changed || self.highlights.len() != before
    }

    /// Convert a window-space pointer position into the note's document
    /// space. The drawing canvas begins below the 44 px header and shifts up
    /// as the note scrolls, so both offsets must be removed or every stroke
    /// (and the eraser) lands tens of pixels away from the pointer.
    fn content_point(&self, position: Point<Pixels>) -> DocPoint {
        DocPoint::new(
            f32::from(position.x) + self.scroll_x,
            (f32::from(position.y) - 44.0 + self.scroll).max(0.0),
        )
    }

    /// Resolve a window-space pointer position to a document caret offset.
    ///
    /// GPUI's `InteractiveText` hover callback reports the glyph the pointer is
    /// over (its start), not the nearest character boundary, so dragging inside
    /// the last word never selected it. The stored layouts let us round to the
    /// closest boundary instead, and they work even when the pointer is outside
    /// the text hitbox (which is exactly what a drag does).
    fn caret_at(&self, position: Point<Pixels>) -> usize {
        let fallback = self.hover_index.min(self.document.len());
        if self.flow_layouts.is_empty() {
            return fallback;
        }
        let y = f32::from(position.y);
        let mut best: Option<&FlowLayout> = None;
        let mut best_distance = f32::MAX;
        for flow in &self.flow_layouts {
            let bounds = flow.layout.bounds();
            let top = f32::from(bounds.origin.y);
            let bottom = top + f32::from(bounds.size.height);
            let distance = if y < top {
                top - y
            } else if y > bottom {
                y - bottom
            } else {
                0.0
            };
            if distance < best_distance {
                best_distance = distance;
                best = Some(flow);
            }
        }
        let Some(flow) = best else {
            return fallback;
        };
        let bounds = flow.layout.bounds();
        let left = f32::from(bounds.origin.x);
        let right = left + f32::from(bounds.size.width);
        let top = f32::from(bounds.origin.y);
        let bottom = top + f32::from(bounds.size.height);
        let clamped = point(
            px(f32::from(position.x).clamp(left, right.max(left))),
            px(y.clamp(top, bottom.max(top))),
        );
        let byte = match flow.layout.index_for_position(clamped) {
            Ok(index) | Err(index) => index,
        };
        flow.nearest_caret(byte, f32::from(position.x))
    }

    /// Pull the latest marker/highlighter weights from settings. Changing a
    /// width in Settings must affect strokes on already-open notes too.
    fn sync_tool_widths(&mut self, cx: &mut Context<Self>) {
        let (marker, highlighter, opacity) = state_update(cx, |state, _| {
            let service = state.service.lock().expect("service");
            let settings = service.settings();
            (settings.marker_width, settings.highlighter_width, settings.stroke_opacity)
        });
        self.stroke_width = marker;
        self.highlight_width = highlighter;
        self.stroke_opacity = opacity;
    }

    /// Scroll ranges and visible text extents on both axes.
    ///
    /// Vertical height comes from the document's line count (note text never
    /// wraps) so a just-typed newline is scrollable immediately. Width uses the
    /// measured flow layouts when available, because glyph widths are not
    /// something we can guess accurately, with a character-count fallback for
    /// the very first frame.
    fn scroll_metrics(&self, window: &Window) -> (f32, f32, f32, f32) {
        let bounds = window.bounds();
        let width = f32::from(bounds.size.width).max(120.0);
        let height = f32::from(bounds.size.height).max(160.0);
        // Header 44 + format pill ~40 + footer 18.
        let visible_height = (height - 102.0).max(60.0);
        let visible_width = (width - 32.0).max(80.0);
        let font = self.style_at_caret().font_size.max(8.0);
        let text = self.document.plain_text();
        let lines = text.split('\n').count().max(1) as f32;
        let mut content_height = lines * font * 1.6 + 32.0;
        let mut content_width = 0.0f32;
        for flow in &self.flow_layouts {
            let size = flow.layout.bounds().size;
            content_height = content_height.max(f32::from(size.height) + 32.0);
            content_width = content_width.max(f32::from(size.width) + 32.0);
        }
        let content_width = content_width.max(visible_width);
        (
            (content_height - visible_height).max(0.0),
            visible_height,
            (content_width - visible_width).max(0.0),
            visible_width,
        )
    }

    fn insert_text(&mut self, text: &str) {
        let start = self.selection.start.min(self.document.len());
        let end = self.selection.end.min(self.document.len());
        self.record_undo();
        if start != end {
            self.document.remove_range(start..end);
        }
        let style = self.pending_style.clone();
        self.document.insert_text(start, text, style);
        let end = start + text.chars().count();
        self.selection = end..end;
        self.selection_anchor = end;
    }

    fn delete_selection(&mut self, backwards: bool) {
        let len = self.document.len();
        let (start, end) = if self.selection.start != self.selection.end {
            (self.selection.start, self.selection.end)
        } else if backwards && self.selection.start > 0 {
            (self.selection.start - 1, self.selection.start)
        } else if !backwards && self.selection.start < len {
            (self.selection.start, self.selection.start + 1)
        } else {
            return;
        };
        self.record_undo();
        self.document.remove_range(start..end);
        self.selection = start..start;
        self.selection_anchor = start;
        self.sync_pending_style();
    }

    /// Character range of the word under a caret offset, used for
    /// double-click selection. Returns an empty range on whitespace.
    fn word_range_at(&self, index: usize) -> Range<usize> {
        let text = self.document.plain_text();
        let chars: Vec<char> = text.chars().collect();
        let mut start = index.min(chars.len());
        let mut end = start;
        while start > 0 && !chars[start - 1].is_whitespace() {
            start -= 1;
        }
        while end < chars.len() && !chars[end].is_whitespace() {
            end += 1;
        }
        start..end
    }

    fn move_caret(&mut self, target: usize, extend: bool) {
        let len = self.document.len();
        let target = target.min(len);
        if extend {
            let anchor = self.selection_anchor;
            self.selection = anchor.min(target)..anchor.max(target);
        } else {
            self.selection_anchor = target;
            self.selection = target..target;
        }
        self.sync_pending_style();
    }

    fn vertical_caret(&self, direction: isize) -> usize {
        let text = self.document.plain_text();
        let chars: Vec<char> = text.chars().collect();
        let caret = self.selection.start.min(chars.len());
        let mut starts = vec![0usize];
        for (i, c) in chars.iter().enumerate() {
            if *c == '\n' {
                starts.push(i + 1);
            }
        }
        let line = starts.iter().position(|s| *s > caret).unwrap_or(starts.len()) - 1;
        let column = caret - starts[line];
        let target_line = (line as isize + direction).clamp(0, starts.len() as isize - 1) as usize;
        (starts[target_line] + column).min(chars.len())
    }

    fn word_boundary(&self, direction: isize) -> usize {
        let text = self.document.plain_text();
        let chars: Vec<char> = text.chars().collect();
        let mut index = self.selection.start.min(chars.len());
        if direction < 0 {
            while index > 0 && chars[index - 1].is_whitespace() {
                index -= 1;
            }
            while index > 0 && !chars[index - 1].is_whitespace() {
                index -= 1;
            }
        } else {
            while index < chars.len() && !chars[index].is_whitespace() {
                index += 1;
            }
            while index < chars.len() && chars[index].is_whitespace() {
                index += 1;
            }
        }
        index
    }

    fn line_edge(&self, end: bool) -> usize {
        let text = self.document.plain_text();
        let chars: Vec<char> = text.chars().collect();
        let caret = self.selection.start.min(chars.len());
        let start = chars[..caret].iter().rposition(|c| *c == '\n').map(|i| i + 1).unwrap_or(0);
        if end {
            chars[start..].iter().position(|c| *c == '\n').map(|i| start + i).unwrap_or(chars.len())
        } else {
            start
        }
    }

    fn handle_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let key = event.keystroke.key.as_str();
        let modifiers = event.keystroke.modifiers;

        if command_modifier(&modifiers) && key == "a" {
            self.selection_anchor = 0;
            self.selection = 0..self.document.len();
            self.sync_pending_style();
            cx.notify();
            return;
        }
        if command_modifier(&modifiers) && key == "c" {
            let selected = self.selected_text();
            if !selected.is_empty() {
                cx.write_to_clipboard(ClipboardItem::new_string(selected));
            }
            return;
        }
        if command_modifier(&modifiers) && key.eq_ignore_ascii_case("v") {
            let text = cx
                .read_from_clipboard()
                .and_then(|item| item.text())
                .or_else(screen_notes_platform::read_clipboard_text);
            if let Some(text) = text {
                self.insert_text(&text);
                self.schedule_persist(cx);
                cx.notify();
            }
            return;
        }
        if command_modifier(&modifiers) && key == "z" {
            if modifiers.shift {
                if let Some(doc) = self.redo.pop() {
                    self.undo.push(self.document.clone());
                    self.document = doc;
                    self.schedule_persist(cx);
                }
            } else if let Some(doc) = self.undo.pop() {
                self.redo.push(self.document.clone());
                self.document = doc;
                self.schedule_persist(cx);
            }
            let len = self.document.len();
            self.selection = len..len;
            self.selection_anchor = len;
            self.sync_pending_style();
            cx.notify();
            return;
        }
        if command_modifier(&modifiers) && key == "h" {
            self.toggle_text_style(
                TextStylePatch {
                    highlight: Some(Some(NotePalette::HIGHLIGHT)),
                    ..Default::default()
                },
                cx,
            );
            return;
        }
        if command_modifier(&modifiers) && matches!(key, "b" | "i" | "u") {
            let patch = match key {
                "b" => TextStylePatch { bold: Some(true), ..Default::default() },
                "i" => TextStylePatch { italic: Some(true), ..Default::default() },
                _ => TextStylePatch { underline: Some(true), ..Default::default() },
            };
            self.toggle_text_style(patch, cx);
            return;
        }
        match key {
            "backspace" => self.delete_selection(true),
            "delete" => self.delete_selection(false),
            "left" => {
                if command_modifier(&modifiers) {
                    let target = self.word_boundary(-1);
                    self.move_caret(target, modifiers.shift);
                } else {
                    let caret = if modifiers.shift { self.selection.end } else { self.selection.start };
                    self.move_caret(caret.saturating_sub(1), modifiers.shift);
                }
            }
            "right" => {
                if command_modifier(&modifiers) {
                    let target = self.word_boundary(1);
                    self.move_caret(target, modifiers.shift);
                } else {
                    let caret = if modifiers.shift { self.selection.end } else { self.selection.start };
                    self.move_caret(caret + 1, modifiers.shift);
                }
            }
            "up" => {
                let target = self.vertical_caret(-1);
                self.move_caret(target, modifiers.shift);
            }
            "down" => {
                let target = self.vertical_caret(1);
                self.move_caret(target, modifiers.shift);
            }
            "home" => {
                let target = self.line_edge(false);
                self.move_caret(target, modifiers.shift);
            }
            "end" => {
                let target = self.line_edge(true);
                self.move_caret(target, modifiers.shift);
            }
            "enter" => self.insert_text("\n"),
            "tab" => self.insert_text("    "),
            "space" => self.insert_text(" "),
            _ => {
                if let Some(character) = event.keystroke.key_char.clone() {
                    if !command_modifier(&modifiers) && !modifiers.alt {
                        self.insert_text(&character);
                    }
                }
            }
        }
        if key == "escape" {
            window.focus(&self.focus_handle);
        }
        self.schedule_persist(cx);
        cx.notify();
    }

    fn selected_text(&self) -> String {
        let text = self.document.plain_text();
        let chars: Vec<char> = text.chars().collect();
        let start = self.selection.start.min(chars.len());
        let end = self.selection.end.min(chars.len());
        chars[start..end.max(start)].iter().collect()
    }

    fn selection_highlighted(&self) -> bool {
        let mut cursor = 0usize;
        for run in &self.document.runs {
            let end = cursor + run.text.chars().count();
            if cursor < self.selection.end && end > self.selection.start {
                return run.style.highlight.is_some();
            }
            cursor = end;
        }
        false
    }

    /// Starts the minimize state machine. Frames are advanced from `render`,
    /// where the live native window geometry can also be updated.
    fn start_minimize(&mut self, cx: &mut Context<Self>) {
        if self.animation.is_some() {
            return;
        }
        if self.editing_title {
            self.commit_title(cx);
        }
        let from = state_update(cx, |state, _| {
            state.service.lock().expect("service lock").get_note(self.id)
                .ok().flatten().map(|note| note.window.bounds)
                .unwrap_or(WindowRect::new(100.0, 100.0, 320.0, 260.0))
        });
        let display = app_display(cx);
        let settings = state_update(cx, |state, _| state.settings_copy());
        let dock = window_bounds(screen_notes_platform::dock_window_title())
            .unwrap_or_else(|| dock_bounds_for(&display, settings.dock_offset_px, settings.dock_corner));
        let board_icon = board_icon_bounds(dock);
        let mut animation = NoteAnimation::new(
            self.id,
            screen_notes_animation::AnimationKind::Minimize,
            from,
            from,
            board_icon,
            settings.reduced_motion,
        );
        animation.start();
        clamp_animation_to_display(&mut animation, &display);
        self.animation = Some(animation);
        self.animation_start = Some(std::time::Instant::now());
        self.minimize_done = false;
        cx.notify();
    }

    /// Advances the animation by wall-clock time, resizes and moves the real
    /// native window, and commits the minimized state on completion.
    ///
    /// The card simply scales down into the board icon while keeping its
    /// aspect ratio; the window is never clipped to a deformed silhouette.
    fn drive_animation(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(animation) = self.animation.as_mut() else {
            return;
        };
        let elapsed = self
            .animation_start
            .map(|start| start.elapsed().as_millis().min(u128::from(u64::MAX)) as u32)
            .unwrap_or(0);
        // Only rewind while the animation is still running. Resetting after it
        // has completed would snap the card back to its start position for the
        // settle frames, which looked like a flash.
        if !animation.reduced_motion && !animation.is_finished() {
            animation.elapsed_ms = 0;
            let _ = animation.tick(elapsed.min(animation.duration_ms));
        }
        let geometry = animation.current_geometry();
        let title = note_window_title(&self.id.to_string());
        // Queued for the same reason as the dock: never resize the native
        // window while GPUI is drawing the frame.
        queue_window_geometry(
            cx,
            title,
            geometry.x,
            geometry.y,
            geometry.width.max(1.0),
            geometry.height.max(1.0),
        );

        // Hold the final icon-sized frame briefly so the card visibly lands
        // before the window is removed.
        let settled = animation.reduced_motion || elapsed >= animation.duration_ms + 40;
        if animation.is_finished() && settled {
            if !self.minimize_done {
                self.minimize_done = true;
                let id = self.id;
                window.defer(cx, move |window, cx| {
                    state_update(cx, |state, cx| state.minimize_note(id, cx));
                    window.remove_window();
                    refresh_basket(cx);
                    refresh_dock(cx);
                });
            }
            self.animation = None;
            self.animation_start = None;
            return;
        }
        window.request_animation_frame();
    }
}

impl Render for NoteView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.advance_move(window, cx);
        self.advance_resize(window, cx);
        self.drive_animation(window, cx);
        let background = self.background;
        let text_color = NotePalette::INK;
        let selected = self.selection.clone();
        let document = self.document.clone();
        let strokes = self.strokes.clone();
        let highlights = self.highlights.clone();
        let current = self.current_stroke.clone();
        let tool = self.tool;
        let color = self.color;
        let stroke_width = self.stroke_width;
        let highlight_width = self.highlight_width;
        let stroke_opacity = self.stroke_opacity;
        let straighten_current = self.straighten_current;
        let focused = self.focus_handle.is_focused(window);
        let caret = if focused && self.selection.start == self.selection.end {
            Some((self.selection.start, self.caret_visible))
        } else {
            None
        };
        let caret_style = self.style_at_caret();
        let folder_label = self.folder_label.clone();
        let (max_scroll, visible_height, max_scroll_x, visible_width) = self.scroll_metrics(window);
        let scroll = self.scroll.clamp(0.0, max_scroll);
        let scroll_x = self.scroll_x.clamp(0.0, max_scroll_x);
        let scrollbar = max_scroll > 0.0;
        let scrollbar_x = max_scroll_x > 0.0;
        // Text layouts measured during the previous frame, collected here so the
        // next pointer event can map pixels back to carets.
        let mut flow_layouts = Vec::new();

        let root = div()
            .size_full()
            .relative()
            .flex()
            .flex_col()
            .bg(rgb(background.to_gpu_rgb()))
            .text_color(rgb(text_color.to_gpu_rgb()))
            .child(
                div()
                    .h(px(44.0))
                    .flex()
                    .items_center()
                    .gap_3()
                    .px_4()
                    .id(SharedString::from(format!("note-header-{}", self.id)))
                    // The whole header is a drag surface, not just the three
                    // dots. Controls and the title editor stop propagation so
                    // they keep their own behaviour.
                    .on_mouse_down(MouseButton::Left, cx.listener(|view, _, _, cx| {
                        if !view.editing_title {
                            view.begin_move(cx);
                        }
                    }))
                    .child(
                        div()
                            .flex()
                            .gap_1()
                            .child(div().w(px(9.0)).h(px(9.0)).rounded_full().bg(rgb(0xFF6B6B)))
                            .child(div().w(px(9.0)).h(px(9.0)).rounded_full().bg(rgb(0xFFC43D)))
                            .child(div().w(px(9.0)).h(px(9.0)).rounded_full().bg(rgb(0x5AC77D))),
                    )
                    .child(if self.editing_title {
                        div()
                            .flex_1()
                            .h(px(26.0))
                            .px_1()
                            .rounded(px(4.0))
                            .bg(rgb(0xFFFFFF))
                            .border_1()
                            .border_color(rgb(0x8A84A0))
                            .text_base()
                            .font_weight(FontWeight::BOLD)
                            .track_focus(&self.title_focus)
                            .id(SharedString::from(format!("title-field-{}", self.id)))
                            .on_click(cx.listener(|view, _, window, _| view.title_focus.focus(window)))
                            .on_key_down(cx.listener(|view, event: &KeyDownEvent, window, cx| {
                                let key = event.keystroke.key.as_str();
                                let modifiers = event.keystroke.modifiers;
                                if key == "enter" {
                                    view.commit_title(cx);
                                    window.focus(&view.focus_handle);
                                } else if key == "escape" {
                                    view.editing_title = false;
                                    window.focus(&view.focus_handle);
                                    cx.notify();
                                } else if key == "backspace" {
                                    view.title_buffer.pop();
                                    cx.notify();
                                } else if key == "delete" {
                                    // Forward-delete is a no-op with the caret
                                    // pinned to the end, but must not insert.
                                    cx.notify();
                                } else if modifiers.control || modifiers.alt || modifiers.platform {
                                    // Leave shortcuts (copy/paste/undo) alone;
                                    // the title field is single-line.
                                } else if let Some(ch) = key_char_for(event) {
                                    view.title_buffer.push_str(&ch);
                                    cx.notify();
                                }
                            }))
                            .child(self.title_buffer.clone())
                            .into_any_element()
                    } else {
                        div()
                            .flex_1()
                            .truncate()
                            .text_base()
                            .font_weight(FontWeight::BOLD)
                            .cursor_text()
                            .rounded(px(4.0))
                            .px_1()
                            .hover(|style| style.bg(rgba(0x14000000)))
                            .id(SharedString::from(format!("edit-title-{}", self.id)))
                            .on_click(cx.listener(|view, _, window, cx| {
                                // A press that turned into a window drag also
                                // produces a click on release. Swallow that one
                                // so dragging the card never opens the editor.
                                let dragged = view
                                    .last_drag_at
                                    .take()
                                    .map(|at| at.elapsed() < Duration::from_millis(400))
                                    .unwrap_or(false);
                                if dragged {
                                    return;
                                }
                                view.title_buffer = view.title.clone();
                                view.editing_title = true;
                                // The editor element does not exist until the
                                // next paint, so focus it after the frame.
                                let focus = view.title_focus.clone();
                                window.defer(cx, move |window, _| {
                                    focus.focus(window);
                                });
                                cx.notify();
                            }))
                            .child(self.title.clone())
                            .into_any_element()
                    })
                    .child(
                        div()
                            .flex()
                            .gap_1()
                            .child(header_button(
                                "pin",
                                SharedString::from(format!("pin-{}", self.id)),
                                !self.pinned,
                                cx,
                                |view, _, cx| {
                                    if view.editing_title {
                                        view.commit_title(cx);
                                    }
                                    view.pinned = !view.pinned;
                                    state_update(cx, |state, _| state.toggle_pin(view.id));
                                    view.persist(cx);
                                    cx.notify();
                                },
                            ))
                            .child(header_button(
                                "minus",
                                SharedString::from(format!("basket-{}", self.id)),
                                false,
                                cx,
                                |view, _, cx| view.start_minimize(cx),
                            ))
                            .child(header_button(
                                "close",
                                SharedString::from(format!("close-{}", self.id)),
                                false,
                                cx,
                                |view, window, cx| view.close_note(window, cx),
                            )),
                    ),
            )
            .child(
                div()
                    .id("note-content")
                    .flex_1()
                    .relative()
                    .overflow_hidden()
                    .track_focus(&self.focus_handle)
                    .on_click(cx.listener(|view, _, window, _| view.focus_handle.focus(window)))
                    .on_key_down(cx.listener(|view, event, window, cx| view.handle_key(event, window, cx)))
                    .on_mouse_down(MouseButton::Left, cx.listener(|view, event: &MouseDownEvent, window, cx| {
                        // Clicking the note always finishes an in-place title edit.
                        if view.editing_title {
                            view.commit_title(cx);
                        }
                        view.focus_handle.focus(window);
                        if view.tool == Tool::Eraser {
                            let at = view.content_point(event.position);
                            let changed = view.erase_at(at, 14.0);
                            view.erased_any |= changed;
                            view.drawing = true;
                            view.current_stroke.clear();
                            cx.notify();
                            return;
                        }
                        if view.tool == Tool::Select {
                            let index = view.caret_at(event.position);
                            if event.click_count >= 2 {
                                let word = view.word_range_at(index);
                                if word.start != word.end {
                                    view.selection_anchor = word.start;
                                    view.selection = word;
                                    view.selecting = true;
                                    view.sync_pending_style();
                                    cx.notify();
                                    return;
                                }
                            }
                            view.selecting = true;
                            if event.modifiers.shift {
                                view.selection = view.selection_anchor.min(index)..view.selection_anchor.max(index);
                            } else {
                                view.selection_anchor = index;
                                view.selection = index..index;
                            }
                            view.sync_pending_style();
                            cx.notify();
                            return;
                        }
                        view.sync_tool_widths(cx);
                        view.drawing = true;
                        view.erased_any = false;
                        view.straighten_current = false;
                        view.last_move = Some(Instant::now());
                        let start = view.content_point(event.position);
                        view.current_stroke = vec![start];
                        view.watch_straighten(cx);
                        cx.notify();
                    }))
                    .on_mouse_move(cx.listener(|view, event: &MouseMoveEvent, _, cx| {
                        if let Some(drag) = view.scroll_drag {
                            if event.dragging() {
                                let position = match drag.axis {
                                    ScrollAxis::Vertical => f32::from(event.position.y),
                                    ScrollAxis::Horizontal => f32::from(event.position.x),
                                };
                                let value = if drag.travel > 0.0 {
                                    drag.start_scroll
                                        + (position - drag.start) / drag.travel * drag.max_scroll
                                } else {
                                    0.0
                                };
                                match drag.axis {
                                    ScrollAxis::Vertical => {
                                        view.scroll = value.clamp(0.0, drag.max_scroll)
                                    }
                                    ScrollAxis::Horizontal => {
                                        view.scroll_x = value.clamp(0.0, drag.max_scroll)
                                    }
                                }
                                cx.notify();
                            }
                            return;
                        }
                        if view.selecting && event.dragging() {
                            // Selection is driven from the content area rather
                            // than the text element so it keeps working while
                            // the pointer is outside the text.
                            let index = view.caret_at(event.position);
                            let anchor = view.selection_anchor;
                            let selection = anchor.min(index)..anchor.max(index);
                            if view.selection != selection {
                                view.selection = selection;
                                view.sync_pending_style();
                                cx.notify();
                            }
                            return;
                        }
                        if !(view.drawing && event.dragging()) {
                            return;
                        }
                        let at = view.content_point(event.position);
                        // The eraser works continuously while the pointer is
                        // held, instead of only at the point where it is released.
                        if view.tool == Tool::Eraser {
                            let changed = view.erase_at(at, 14.0);
                            view.erased_any |= changed;
                            cx.notify();
                            return;
                        }
                        view.current_stroke.push(at);
                        view.last_move = Some(Instant::now());
                        cx.notify();
                    }))
                    .on_mouse_up(MouseButton::Left, cx.listener(|view, event: &MouseUpEvent, _, cx| {
                        if view.scroll_drag.take().is_some() {
                            cx.notify();
                            return;
                        }
                        if view.selecting {
                            // Apply the release position too: the last mouse
                            // move can be coalesced away, which used to leave
                            // the final word out of the selection.
                            let index = view.caret_at(event.position);
                            let anchor = view.selection_anchor;
                            view.selection = anchor.min(index)..anchor.max(index);
                            view.selecting = false;
                            view.sync_pending_style();
                            cx.notify();
                        }
                        if !view.drawing { return; }
                        view.drawing = false;
                        if view.tool == Tool::Eraser {
                            view.current_stroke.clear();
                            if view.erased_any {
                                view.erased_any = false;
                                view.schedule_persist(cx);
                            }
                            cx.notify();
                            return;
                        }
                        if view.current_stroke.len() >= 2 {
                            match view.tool {
                                Tool::Marker | Tool::Highlighter => {
                                    let marker = view.tool == Tool::Marker;
                                    let stroke_tool = if marker {
                                        StrokeTool::Marker
                                    } else {
                                        StrokeTool::Highlighter
                                    };
                                    let mut stroke = DrawingStroke::new(
                                        stroke_tool,
                                        view.color,
                                        if marker { view.stroke_width } else { view.highlight_width },
                                        if marker { view.stroke_opacity } else { view.stroke_opacity.min(0.45) },
                                        view.strokes.len() as u32,
                                    );
                                    let points = if view.straighten_current {
                                        vec![view.current_stroke[0], *view.current_stroke.last().unwrap()]
                                    } else {
                                        view.current_stroke.clone()
                                    };
                                    for point in points {
                                        stroke.push(point);
                                    }
                                    view.strokes.push(stroke);
                                }
                                Tool::Eraser | Tool::Select => {}
                            }
                            view.schedule_persist(cx);
                        }
                        view.current_stroke.clear();
                        cx.notify();
                    }))
                    .on_scroll_wheel(cx.listener(|view, event: &ScrollWheelEvent, window, cx| {
                        let (mut delta_x, mut delta_y) = match event.delta {
                            ScrollDelta::Pixels(delta) => {
                                (f32::from(delta.x), f32::from(delta.y))
                            }
                            ScrollDelta::Lines(point) => (point.x * 24.0, point.y * 24.0),
                        };
                        // Shift + wheel pans sideways. Some platforms already
                        // report the swapped delta as X, so only translate when
                        // the event carries no horizontal component.
                        if event.modifiers.shift && delta_x == 0.0 {
                            delta_x = delta_y;
                            delta_y = 0.0;
                        }
                        let (max_scroll, _, max_scroll_x, _) = view.scroll_metrics(window);
                        view.scroll = (view.scroll - delta_y).clamp(0.0, max_scroll);
                        view.scroll_x = (view.scroll_x - delta_x).clamp(0.0, max_scroll_x);
                        // Debounced: a wheel spin must not write to SQLite per tick.
                        view.schedule_persist(cx);
                        cx.notify();
                    }))
                    .child(
                        canvas(
                            move |_, _, _| (
                                strokes.clone(),
                                highlights.clone(),
                                current.clone(),
                                tool,
                                color,
                                stroke_width,
                                highlight_width,
                                stroke_opacity,
                                straighten_current,
                            ),
                            move |_bounds,
                                  (strokes, highlights, current, tool, color, stroke_width, highlight_width, stroke_opacity, straighten_current),
                                  paint_window,
                                  _| {
                                for region in &highlights {
                                    let alpha = (region.opacity * 255.0) as u32;
                                    let hex = (alpha << 24)
                                        | ((region.color.r as u32) << 16)
                                        | ((region.color.g as u32) << 8)
                                        | (region.color.b as u32);
                                    let mut builder = PathBuilder::fill();
                                    builder.move_to(point(px(region.rect.x), px(region.rect.y)));
                                    builder.line_to(point(px(region.rect.x + region.rect.width), px(region.rect.y)));
                                    builder.line_to(point(px(region.rect.x + region.rect.width), px(region.rect.y + region.rect.height)));
                                    builder.line_to(point(px(region.rect.x), px(region.rect.y + region.rect.height)));
                                    builder.close();
                                    if let Ok(path) = builder.build() {
                                        paint_window.paint_path(path, rgba(hex));
                                    }
                                }
                                let mut all = strokes.clone();
                                if tool != Tool::Eraser && current.len() >= 2 {
                                    let marker = tool != Tool::Highlighter;
                                    let mut stroke = DrawingStroke::new(
                                        if marker { StrokeTool::Marker } else { StrokeTool::Highlighter },
                                        color,
                                        if marker { stroke_width } else { highlight_width },
                                        if marker { stroke_opacity } else { stroke_opacity.min(0.45) },
                                        999,
                                    );
                                    let preview = if straighten_current {
                                        vec![current[0], *current.last().unwrap()]
                                    } else {
                                        current.clone()
                                    };
                                    for point in preview { stroke.push(point); }
                                    all.push(stroke);
                                }
                                for stroke in &all {
                                    if stroke.points.len() < 2 { continue; }
                                    let alpha = (stroke.opacity * 255.0) as u32;
                                    let hex = (alpha << 24)
                                        | ((stroke.color.r as u32) << 16)
                                        | ((stroke.color.g as u32) << 8)
                                        | (stroke.color.b as u32);
                                    let mut builder = PathBuilder::stroke(px(stroke.width));
                                    let first = &stroke.points[0];
                                    builder.move_to(point(px(first.x), px(first.y)));
                                    for doc_point in stroke.points.iter().skip(1) {
                                        builder.line_to(point(px(doc_point.x), px(doc_point.y)));
                                    }
                                    if let Ok(path) = builder.build() {
                                        paint_window.paint_path(path, rgba(hex));
                                    }
                                }
                            },
                        )
                        .absolute()
                        .inset_0()
                        .top(px(-scroll))
                        .left(px(-scroll_x)),
                    )
                    .child(
                        div()
                            .absolute()
                            .top(px(-scroll))
                            .left(px(-scroll_x))
                            .w_full()
                            .p_4()
                            .child(render_document(
                                &document,
                                &selected,
                                caret,
                                &cx.weak_entity(),
                                &mut flow_layouts,
                            )),
                    )
                    .children({
                        let mut bars: Vec<AnyElement> = Vec::new();
                        // Track lengths use the real content-box sizes so the
                        // thumb travel matches the pixels under the pointer.
                        let v_track = (visible_height - 4.0).max(20.0);
                        let h_track = (visible_width + 28.0).max(20.0);
                        if scrollbar {
                            let thumb = (visible_height / (visible_height + max_scroll) * v_track)
                                .max(24.0)
                                .min(v_track);
                            let travel = (v_track - thumb).max(1.0);
                            let top = if max_scroll > 0.0 {
                                scroll / max_scroll * travel
                            } else {
                                0.0
                            };
                            let drag = ScrollDrag {
                                axis: ScrollAxis::Vertical,
                                start: 0.0,
                                start_scroll: scroll,
                                travel,
                                max_scroll,
                            };
                            bars.push(
                                div()
                                    .absolute()
                                    .right(px(2.0))
                                    .top(px(2.0))
                                    .bottom(px(2.0))
                                    .w(px(8.0))
                                    .rounded_full()
                                    .bg(rgba(0x25292E18))
                                    .child(
                                        div()
                                            .absolute()
                                            .left(px(0.0))
                                            .right(px(0.0))
                                            .top(px(top))
                                            .h(px(thumb))
                                            .rounded_full()
                                            .bg(rgba(0x25292E70))
                                            .hover(|style| style.bg(rgba(0x25292EA0)))
                                            .cursor_pointer()
                                            .id(SharedString::from(format!("scroll-y-{}", self.id)))
                                            .on_mouse_down(
                                                MouseButton::Left,
                                                cx.listener(move |view, event: &MouseDownEvent, _, cx| {
                                                    view.scroll_drag = Some(ScrollDrag {
                                                        start: f32::from(event.position.y),
                                                        ..drag
                                                    });
                                                    cx.stop_propagation();
                                                    cx.notify();
                                                }),
                                            ),
                                    )
                                    .into_any_element(),
                            );
                        }
                        if scrollbar_x {
                            let thumb = (visible_width / (visible_width + max_scroll_x) * h_track)
                                .max(24.0)
                                .min(h_track);
                            let travel = (h_track - thumb).max(1.0);
                            let left = if max_scroll_x > 0.0 {
                                scroll_x / max_scroll_x * travel
                            } else {
                                0.0
                            };
                            let drag = ScrollDrag {
                                axis: ScrollAxis::Horizontal,
                                start: 0.0,
                                start_scroll: scroll_x,
                                travel,
                                max_scroll: max_scroll_x,
                            };
                            bars.push(
                                div()
                                    .absolute()
                                    .left(px(2.0))
                                    .right(px(2.0))
                                    .bottom(px(2.0))
                                    .h(px(8.0))
                                    .rounded_full()
                                    .bg(rgba(0x25292E18))
                                    .child(
                                        div()
                                            .absolute()
                                            .top(px(0.0))
                                            .bottom(px(0.0))
                                            .left(px(left))
                                            .w(px(thumb))
                                            .rounded_full()
                                            .bg(rgba(0x25292E70))
                                            .hover(|style| style.bg(rgba(0x25292EA0)))
                                            .cursor_pointer()
                                            .id(SharedString::from(format!("scroll-x-{}", self.id)))
                                            .on_mouse_down(
                                                MouseButton::Left,
                                                cx.listener(move |view, event: &MouseDownEvent, _, cx| {
                                                    view.scroll_drag = Some(ScrollDrag {
                                                        start: f32::from(event.position.x),
                                                        ..drag
                                                    });
                                                    cx.stop_propagation();
                                                    cx.notify();
                                                }),
                                            ),
                                    )
                                    .into_any_element(),
                            );
                        }
                        bars
                    }),
            )
            .child(
                div()
                    .flex()
                    .justify_center()
                    .pb_2()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_1()
                            .px_2()
                            .py_1()
                            .rounded_full()
                            .bg(rgb(0x24242E))
                            .child(text_button("A-", "fmt-size-down", cx, |view, cx| {
                                view.bump_font_size(-2.0, cx);
                            }))
                            .child(text_button("A+", "fmt-size-up", cx, |view, cx| {
                                view.bump_font_size(2.0, cx);
                            }))
                            .child(format_button("bold", "fmt-bold", caret_style.bold, false, cx, |view, cx| {
                                view.toggle_text_style(
                                    TextStylePatch { bold: Some(true), ..Default::default() },
                                    cx,
                                );
                            }))
                            .child(format_button("italic", "fmt-italic", caret_style.italic, false, cx, |view, cx| {
                                view.toggle_text_style(
                                    TextStylePatch { italic: Some(true), ..Default::default() },
                                    cx,
                                );
                            }))
                            .child(format_button("underline", "fmt-underline", caret_style.underline, false, cx, |view, cx| {
                                view.toggle_text_style(
                                    TextStylePatch { underline: Some(true), ..Default::default() },
                                    cx,
                                );
                            }))
                            .child(format_button("text-highlight", "fmt-highlight", caret_style.highlight.is_some(), true, cx, |view, cx| {
                                view.toggle_text_style(
                                    TextStylePatch {
                                        highlight: Some(Some(NotePalette::HIGHLIGHT)),
                                        ..Default::default()
                                    },
                                    cx,
                                );
                            }))
                            .child(format_button("cursor", "tool-select", tool == Tool::Select, false, cx, |view, cx| {
                                view.tool = Tool::Select;
                                view.drawing = false;
                                state_update(cx, |state, _| state.set_tool(Tool::Select));
                                cx.notify();
                            }))
                            .child(format_button("marker", "tool-marker", tool == Tool::Marker, false, cx, |view, cx| {
                                view.tool = Tool::Marker;
                                state_update(cx, |state, _| state.set_tool(Tool::Marker));
                                cx.notify();
                            }))
                            .child(format_button("highlighter", "tool-highlighter", tool == Tool::Highlighter, false, cx, |view, cx| {
                                view.tool = Tool::Highlighter;
                                state_update(cx, |state, _| state.set_tool(Tool::Highlighter));
                                cx.notify();
                            }))
                            .child(format_button("eraser", "tool-eraser", tool == Tool::Eraser, false, cx, |view, cx| {
                                view.tool = Tool::Eraser;
                                state_update(cx, |state, _| state.set_tool(Tool::Eraser));
                                cx.notify();
                            })),
                    ),
            )
            .child(
                div()
                    .h(px(18.0))
                    .flex()
                    .items_center()
                    .justify_between()
                    .px_4()
                    .text_xs()
                    .text_color(rgb(0x6E6A7A))
                    .child(
                        div()
                            .cursor_pointer()
                            .id(SharedString::from(format!("folder-cycle-{}", self.id)))
                            .on_click(cx.listener(|view, _, _, cx| view.cycle_folder(cx)))
                            .child(format!("Folder: {folder_label}")),
                    ),
            )
            .child(
                div()
                    .absolute()
                    .bottom(px(1.0))
                    .right(px(1.0))
                    .w(px(24.0))
                    .h(px(24.0))
                    .cursor_pointer()
                    .id(SharedString::from(format!("resize-{}", self.id)))
                    .on_mouse_down(MouseButton::Left, cx.listener(|view, _, _, cx| view.begin_resize(cx)))
                    .child(
                        svg()
                            .path(icons::icon_path("resize", "muted"))
                            .w(px(16.0))
                            .h(px(16.0))
                            .text_color(rgb(0x6E6A7A)),
                    ),
            );

        self.flow_layouts = flow_layouts;
        root
    }
}

/// Minimal icon control in the card header (pin / expand / basket / close).
fn header_button(
    icon: &'static str,
    id: SharedString,
    _muted: bool,
    cx: &mut Context<NoteView>,
    action: impl Fn(&mut NoteView, &mut Window, &mut Context<NoteView>) + 'static,
) -> impl IntoElement {
    div()
        .w(px(30.0))
        .h(px(30.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .bg(rgba(0x0A000000))
        .hover(|style| style.bg(rgba(0x26000000)))
        .cursor_pointer()
        .child(
            svg()
                .path(icons::icon_path(icon, "dark"))
                .w(px(17.0))
                .h(px(17.0))
                .text_color(rgb(0x25292E)),
        )
        .id(id)
        // Pressing a control must not start a header drag underneath it.
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_click(cx.listener(move |view, _, window, cx| action(view, window, cx)))
}

/// Compact control inside the dark floating format pill.
fn text_button(
    label: &'static str,
    id: &'static str,
    cx: &mut Context<NoteView>,
    action: impl Fn(&mut NoteView, &mut Context<NoteView>) + 'static,
) -> impl IntoElement {
    div()
        .w(px(24.0))
        .h(px(24.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .hover(|style| style.bg(rgba(0x2AFFFFFF)))
        .cursor_pointer()
        .text_xs()
        .font_weight(FontWeight::MEDIUM)
        .text_color(rgb(0xFFFFFF))
        .child(label)
        .id(id)
        .on_click(cx.listener(move |view, _, _, cx| action(view, cx)))
}

fn format_button(
    icon: &'static str,
    id: &'static str,
    active: bool,
    accent: bool,
    cx: &mut Context<NoteView>,
    action: impl Fn(&mut NoteView, &mut Context<NoteView>) + 'static,
) -> impl IntoElement {
    div()
        .w(px(24.0))
        .h(px(24.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .bg(if active { rgba(0x45FFFFFF) } else { rgba(0x00000000) })
        .hover(|style| style.bg(rgba(0x2AFFFFFF)))
        .cursor_pointer()
        .child(
            svg()
                .path(icons::icon_path(
                    icon,
                    if accent { "accent" } else { "light" },
                ))
                .w(px(15.0))
                .h(px(15.0))
                .text_color(rgb(if accent { 0xFFC947 } else { 0xFFFFFF })),
        )
        .id(id)
        .on_click(cx.listener(move |view, _, _, cx| action(view, cx)))
}

fn insertion_bar() -> impl IntoElement {
    div()
        .w(px(2.0))
        .h(px(17.0))
        .mx(px(1.0))
        .rounded(px(1.0))
        .flex_shrink_0()
        .bg(rgb(0x25292E))
}

/// Layout-affecting part of a run style. Bold, italic, underline and text
/// highlight are deliberately absent: applying one of them splits a run, but
/// must not create a new line box and push the rest of the paragraph around.
type FlowKey = (u32, u8, u8, u32);

#[derive(Clone, Debug, PartialEq)]
struct FlowSpan {
    /// UTF-8 byte range inside the flow text.
    range: Range<usize>,
    style: screen_notes_domain::TextStyle,
}

/// One continuous text element covering every run that shares layout styles.
#[derive(Clone, Debug, PartialEq)]
struct TextFlow {
    key: FlowKey,
    text: String,
    spans: Vec<FlowSpan>,
    /// Global character offsets covered by this flow (prefix excluded).
    doc_start: usize,
    doc_end: usize,
    prefix_chars: usize,
    font_size: f32,
    align: TextAlign,
}

fn effective_font_size(style: &screen_notes_domain::TextStyle) -> f32 {
    use screen_notes_domain::HeadingLevel;
    match style.heading {
        Some(HeadingLevel::H1) => 22.0,
        Some(HeadingLevel::H2) => 18.0,
        Some(HeadingLevel::H3) => 15.0,
        None => style.font_size,
    }
}

fn flow_key(style: &screen_notes_domain::TextStyle) -> FlowKey {
    use screen_notes_domain::{ListKind, TextAlignment};
    let align = match style.alignment {
        TextAlignment::Left => 0,
        TextAlignment::Center => 1,
        TextAlignment::Right => 2,
    };
    let list = match style.list {
        None => 0,
        Some(ListKind::Bullet) => 1,
        Some(ListKind::Numbered) => 2,
    };
    (
        effective_font_size(style).to_bits(),
        align,
        list,
        style.paragraph_spacing.to_bits(),
    )
}

fn align_of(style: &screen_notes_domain::TextStyle) -> TextAlign {
    match style.alignment {
        screen_notes_domain::TextAlignment::Left => TextAlign::Left,
        screen_notes_domain::TextAlignment::Center => TextAlign::Center,
        screen_notes_domain::TextAlignment::Right => TextAlign::Right,
    }
}

/// Consecutive runs with equal layout styles become one flow. Only changes
/// that genuinely alter layout (heading size, list prefix, alignment,
/// paragraph spacing) start a new flow, so decorators can never reflow text.
fn build_flows(document: &RichTextDocument) -> Vec<TextFlow> {
    let mut flows: Vec<TextFlow> = Vec::new();
    let mut cursor = 0usize;
    for run in &document.runs {
        let start = cursor;
        let end = cursor + run.text.chars().count();
        cursor = end;
        let key = flow_key(&run.style);
        let fresh = flows.last().map_or(true, |flow| flow.key != key);
        if fresh {
            flows.push(TextFlow {
                key,
                text: String::new(),
                spans: Vec::new(),
                doc_start: start,
                doc_end: end,
                prefix_chars: 0,
                font_size: effective_font_size(&run.style),
                align: align_of(&run.style),
            });
        }
        let flow = flows.last_mut().expect("flow");
        if flow.spans.is_empty() {
            let prefix = match run.style.list {
                Some(screen_notes_domain::ListKind::Bullet) => "• ",
                Some(screen_notes_domain::ListKind::Numbered) => "1. ",
                None => "",
            };
            if !prefix.is_empty() {
                let bytes = prefix.len();
                flow.text.push_str(prefix);
                flow.spans.push(FlowSpan {
                    range: 0..bytes,
                    style: run.style.clone(),
                });
                flow.prefix_chars = prefix.chars().count();
            }
        }
        let from = flow.text.len();
        flow.text.push_str(&run.text);
        let to = flow.text.len();
        flow.spans.push(FlowSpan {
            range: from..to,
            style: run.style.clone(),
        });
        flow.doc_end = end;
    }
    flows
}

/// Byte offset of every character boundary, plus the end of the text.
fn flow_char_offsets(text: &str) -> Vec<usize> {
    let mut offsets = Vec::with_capacity(text.chars().count() + 1);
    offsets.extend(text.char_indices().map(|(byte, _)| byte));
    offsets.push(text.len());
    offsets
}

/// Builds GPUI text runs for one flow, splitting at style, selection and caret
/// boundaries. All styling lives inside a single `StyledText`, so hovering or
/// formatting never adds extra flex children to the note.
fn flow_text_runs(
    flow: &TextFlow,
    selected: &Range<usize>,
    caret: Option<(usize, bool)>,
) -> Vec<gpui::TextRun> {
    let offsets = flow_char_offsets(&flow.text);
    let chars = offsets.len() - 1;
    let to_local = |global: usize| {
        global
            .clamp(flow.doc_start, flow.doc_end)
            .saturating_sub(flow.doc_start)
            .saturating_add(flow.prefix_chars)
            .min(chars)
    };
    let selection = if selected.start != selected.end {
        let start = to_local(selected.start);
        let end = to_local(selected.end);
        if end > start {
            Some((start, end))
        } else {
            None
        }
    } else {
        None
    };
    let caret_local = caret.and_then(|(offset, visible)| {
        let index = to_local(offset);
        if visible && index < chars {
            Some(index)
        } else {
            None
        }
    });

    let mut boundaries = vec![0usize, chars];
    // Decorators such as bold/italic/underline change the style of a span
    // without changing the flow's layout. The run builder must still split
    // at each span edge, otherwise the whole flow inherits the style of its
    // first span and formatting appears to do nothing.
    for span in &flow.spans {
        boundaries.push(offsets.partition_point(|offset| *offset < span.range.start));
        boundaries.push(offsets.partition_point(|offset| *offset < span.range.end));
    }
    if let Some((start, end)) = selection {
        boundaries.push(start);
        boundaries.push(end);
    }
    if let Some(index) = caret_local {
        boundaries.push(index);
        boundaries.push((index + 1).min(chars));
    }
    boundaries.sort_unstable();
    boundaries.dedup();

    let mut runs = Vec::with_capacity(boundaries.len().saturating_sub(1));
    for pair in boundaries.windows(2) {
        let (from, to) = (pair[0], pair[1]);
        if from >= to {
            continue;
        }
        let byte_start = offsets[from];
        let byte_end = offsets[to];
        let span = flow
            .spans
            .iter()
            .find(|span| span.range.start <= byte_start && byte_start < span.range.end)
            .or_else(|| flow.spans.last())
            .expect("flow has at least one span");
        let style = &span.style;
        let is_selected = selection.map(|(a, b)| from >= a && to <= b).unwrap_or(false);
        let is_caret = caret_local
            .map(|index| from == index && to == (index + 1).min(chars))
            .unwrap_or(false);
        runs.push(gpui::TextRun {
            len: byte_end - byte_start,
            font: gpui::Font {
                family: style.font_family.clone().into(),
                features: Default::default(),
                fallbacks: None,
                weight: if style.bold {
                    FontWeight::BOLD
                } else {
                    FontWeight::default()
                },
                style: if style.italic {
                    FontStyle::Italic
                } else {
                    FontStyle::Normal
                },
            },
            color: if is_caret {
                rgb(0x25292E).into()
            } else {
                rgb(style.color.to_gpu_rgb()).into()
            },
            background_color: if is_caret {
                Some(rgb(0x8C8FA0).into())
            } else if is_selected {
                Some(rgb(0xC9D9F0).into())
            } else {
                style.highlight.map(|color| rgb(color.to_gpu_rgb()).into())
            },
            underline: if style.underline {
                Some(UnderlineStyle {
                    thickness: px(1.5),
                    color: Some(rgb(style.color.to_gpu_rgb()).into()),
                    wavy: false,
                })
            } else {
                None
            },
            strikethrough: if style.strikethrough {
                Some(StrikethroughStyle {
                    thickness: px(1.5),
                    color: Some(rgb(style.color.to_gpu_rgb()).into()),
                })
            } else {
                None
            },
        });
    }
    runs
}

/// Renders the rich-text document as continuous text flows with real
/// glyph-level hit testing. Selection, caret and decorators are all styled
/// ranges inside a flow, never extra layout children.
fn render_document(
    document: &RichTextDocument,
    selected: &Range<usize>,
    caret: Option<(usize, bool)>,
    weak: &gpui::WeakEntity<NoteView>,
    layouts: &mut Vec<FlowLayout>,
) -> impl IntoElement {
    let flows = build_flows(document);
    let doc_len = document.len();
    // An end-of-document caret highlights the last glyph so it never needs an
    // extra layout child.
    let effective_caret = caret.and_then(|(offset, visible)| {
        if !visible || offset > doc_len {
            return None;
        }
        if offset == doc_len && doc_len > 0 {
            Some((doc_len - 1, true))
        } else {
            Some((offset, true))
        }
    });

    let mut elements: Vec<AnyElement> = Vec::new();
    if flows.is_empty() {
        if effective_caret.is_some() {
            elements.push(div().flex().items_center().child(insertion_bar()).into_any_element());
        }
        return div().w_full().children(elements);
    }

    for (index, flow) in flows.iter().enumerate() {
        let text = flow.text.clone();
        let doc_start = flow.doc_start;
        let prefix_chars = flow.prefix_chars;
        let weak = weak.clone();
        let styled = StyledText::new(text.clone()).with_runs(flow_text_runs(flow, selected, effective_caret));
        // Keep a clone of the layout: the `Rc` inside it is filled in when the
        // text is measured during this frame, so pointer events next frame can
        // use it to resolve a caret.
        layouts.push(FlowLayout {
            doc_start,
            prefix_chars,
            text: text.clone(),
            layout: styled.layout().clone(),
        });
        let interactive = InteractiveText::new(
            SharedString::from(format!("doc-flow-{index}")),
            styled,
        )
        .on_hover(move |byte_index, _, _, cx| {
            if let Some(ix) = byte_index {
                let mut end = ix.min(text.len());
                while end > 0 && !text.is_char_boundary(end) {
                    end -= 1;
                }
                let char_index = text[..end].chars().count();
                let global = doc_start + char_index.saturating_sub(prefix_chars);
                let _ = weak.update(cx, |view, cx| view.hover_at(global, cx));
            }
        });
        elements.push(
            div()
                .w_full()
                .flex()
                .items_center()
                .line_height(relative(1.6))
                .text_size(px(flow.font_size))
                .text_align(flow.align)
                .child(interactive)
                .into_any_element(),
        );
    }
    div().w_full().children(elements)
}

// ---------------------------------------------------------------------------
// Basket
// ---------------------------------------------------------------------------

struct BasketView {
    notes: Vec<StickyNote>,
    focus_handle: FocusHandle,
}

impl BasketView {
    fn new(notes: Vec<StickyNote>, cx: &mut Context<Self>) -> Self {
        Self { notes, focus_handle: cx.focus_handle() }
    }

    fn set_notes(&mut self, notes: Vec<StickyNote>, cx: &mut Context<Self>) {
        self.notes = notes;
        cx.notify();
    }
}

impl Render for BasketView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let notes = self.notes.clone();
        div()
            .size_full()
            .flex()
            .flex_col()
            .p_3()
            .gap_2()
            .bg(rgb(0xFAFAF7))
            .track_focus(&self.focus_handle)
            .child(
                div()
                    .text_sm()
                    .font_weight(FontWeight::MEDIUM)
                    .cursor_pointer()
                    .id("basket-drag")
                    .on_mouse_down(MouseButton::Left, |_, window, _| {
                        if !start_window_drag("Screen Notes Basket") {
                            // X11 and macOS can hand the move to the window manager
                            // or AppKit through GPUI directly.
                            window.start_window_move();
                        }
                    })
                    .child("Basket"),
            )
            .children(if notes.is_empty() {
                vec![div().text_xs().text_color(rgb(0x80868B)).child("No minimized notes").into_any_element()]
            } else {
                Vec::new()
            })
            .children(notes.into_iter().map(|note| {
                let id = note.id;
                let title = note.title.clone().unwrap_or_else(|| "Untitled note".into());
                let preview = note.document.plain_text();
                let folder = note.organization.folder;
                div()
                    .p_2()
                    .rounded(px(8.0))
                    .bg(rgb(note.appearance.background.to_gpu_rgb()))
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(div().text_xs().font_weight(FontWeight::MEDIUM).child(title))
                    .child(div().text_xs().child(preview.chars().take(48).collect::<String>()))
                    .child(
                        div()
                            .flex()
                            .gap_2()
                            .child(div().text_xs().text_color(rgb(0x5F6368)).child(format!("{:?}", folder)))
                            .child(
                                div()
                                    .ml_auto()
                                    .text_xs()
                                    .cursor_pointer()
                                    .child("Restore")
                                    .id(SharedString::from(format!("restore-{}", id)))
                                    .on_click(cx.listener(move |_, _, _, cx| {
                                        state_update(cx, |state, cx| state.restore_note(id, cx));
                                        refresh_basket(cx);
                                        refresh_dock(cx);
                                    })),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .cursor_pointer()
                                    .text_color(rgb(0xC52222))
                                    .child("Delete")
                                    .id(SharedString::from(format!("delete-{}", id)))
                                    .on_click(cx.listener(move |_, _, _, cx| {
                                        state_update(cx, |state, _| {
                                            let _ = state.service.lock().expect("service").delete_note(id);
                                        });
                                        refresh_basket(cx);
                                        refresh_dock(cx);
                                    })),
                            ),
                    )
            }))
    }
}

// ---------------------------------------------------------------------------
// Board
// ---------------------------------------------------------------------------

struct BoardView {
    notes: Vec<StickyNote>,
    folders: Vec<NoteFolder>,
    query: String,
    active_folder: Option<FolderId>,
    focus_handle: FocusHandle,
}

impl BoardView {
    fn new(notes: Vec<StickyNote>, folders: Vec<NoteFolder>, cx: &mut Context<Self>) -> Self {
        Self { notes, folders, query: String::new(), active_folder: None, focus_handle: cx.focus_handle() }
    }

    fn set_data(&mut self, notes: Vec<StickyNote>, folders: Vec<NoteFolder>, cx: &mut Context<Self>) {
        self.notes = notes;
        self.folders = folders;
        cx.notify();
    }

    fn refresh(&mut self, cx: &mut Context<Self>) {
        let (notes, folders) = board_data(cx);
        self.set_data(notes, folders, cx);
    }
}

fn board_data(cx: &mut App) -> (Vec<StickyNote>, Vec<NoteFolder>) {
    state_update(cx, |state, _| {
        let service = state.service.lock().expect("service");
        (service.list_notes().unwrap_or_default(), service.list_folders().unwrap_or_default())
    })
}

fn basket_data(cx: &mut App) -> Vec<StickyNote> {
    state_update(cx, |state, _| {
        state.service.lock().expect("service").basket_notes().unwrap_or_default()
    })
}

fn refresh_basket(cx: &mut App) {
    let notes = basket_data(cx);
    let handle = state_update(cx, |state, _| state.basket.lock().expect("basket").clone());
    if let Some(handle) = handle {
        let _ = handle.update(cx, |view, _, cx| view.set_notes(notes, cx));
    }
}

fn refresh_dock(_cx: &mut App) {
    // The dock no longer carries a basket badge; minimized notes are visible
    // on the blackboard, so no dock state needs refreshing after a minimize.
}

impl Render for BoardView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let query = self.query.clone();
        let folders = self.folders.clone();
        let active = self.active_folder;
        let notes: Vec<StickyNote> = self
            .notes
            .iter()
            .filter(|note| active.is_none() || note.organization.folder == active)
            .filter(|note| {
                query.is_empty()
                    || note.document.plain_text().to_lowercase().contains(&query.to_lowercase())
                    || note.title.as_deref().unwrap_or("").to_lowercase().contains(&query.to_lowercase())
            })
            .cloned()
            .collect();

        // Group every note under its folder, then under its creation-date
        // section. `created_at` is immutable, so moving or reopening a card
        // never moves it to another section.
        let active_folder = active.and_then(|id| folders.iter().find(|folder| folder.id == id).cloned());
        let now = Utc::now();
        let folder_targets: Vec<(Option<FolderId>, String)> = if active.is_none() {
            let mut targets = vec![(None, "Unfiled".to_string())];
            targets.extend(folders.iter().map(|folder| (Some(folder.id), folder.name.clone())));
            targets
        } else {
            folders
                .iter()
                .filter(|folder| Some(folder.id) == active)
                .map(|folder| (Some(folder.id), folder.name.clone()))
                .collect()
        };
        let mut sections: Vec<(String, Vec<(DateGroup, Vec<StickyNote>)>)> = Vec::new();
        for (folder_id, label) in folder_targets {
            let mut groups: Vec<(DateGroup, Vec<StickyNote>)> = Vec::new();
            for group in group_order() {
                let grouped: Vec<StickyNote> = notes
                    .iter()
                    .filter(|note| note.organization.folder == folder_id && group_for(note.created_at, now) == group)
                    .cloned()
                    .collect();
                if !grouped.is_empty() {
                    groups.push((group, grouped));
                }
            }
            if !groups.is_empty() {
                sections.push((label, groups));
            }
        }

        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(0xF6F5F1))
            .track_focus(&self.focus_handle)
            .child(
                div()
                    .h(px(52.0))
                    .flex()
                    .items_center()
                    .gap_3()
                    .px_4()
                    .border_b_1()
                    .border_color(rgb(0xE2E1DC))
                    .child(
                        div()
                            .flex_1()
                            .h_full()
                            .flex()
                            .items_center()
                            .text_base()
                            .font_weight(FontWeight::MEDIUM)
                            .cursor_pointer()
                            .id("board-drag")
                            .on_mouse_down(MouseButton::Left, |_, window, _| {
                                if !start_window_drag("Screen Notes Board") {
                                    // X11 and macOS can hand the move to the window manager
                                    // or AppKit through GPUI directly.
                                    window.start_window_move();
                                }
                            })
                            .child("Board"),
                    )
                    .child(
                        div()
                            .ml_auto()
                            .px_3()
                            .py_1()
                            .rounded(px(6.0))
                            .bg(rgb(0xFFFFFF))
                            .border_1()
                            .border_color(rgb(0xD8D7D1))
                            .cursor_text()
                            .id("board-search")
                            .on_click(cx.listener(|view, _, window, _| view.focus_handle.focus(window)))
                            .on_key_down(cx.listener(|view, event: &KeyDownEvent, _, cx| {
                                let key = event.keystroke.key.as_str();
                                if key == "backspace" {
                                    view.query.pop();
                                } else if key == "escape" {
                                    view.query.clear();
                                } else if !command_modifier(&event.keystroke.modifiers) && !event.keystroke.modifiers.alt {
                                    if let Some(ch) = event.keystroke.key_char.clone() {
                                        view.query.push_str(&ch);
                                    }
                                }
                                cx.notify();
                            }))
                            .child(format!("Search: {}", if query.is_empty() { "all" } else { &query })),
                    ),
            )
            .child(
                div()
                    .h(px(40.0))
                    .flex()
                    .items_center()
                    .gap_2()
                    .px_4()
                    .child(folder_chip("All", None, active, cx))
                    .children(folders.into_iter().map(|folder| folder_chip(&folder.name, Some(folder.id), active, cx)))
                    .child(
                        div()
                            .px_2()
                            .py_1()
                            .rounded(px(6.0))
                            .bg(rgb(0xE8EAE5))
                            .cursor_pointer()
                            .text_xs()
                            .child("+ Folder")
                            .id("add-folder")
                            .on_click(cx.listener(|_, _, _, cx| {
                                state_update(cx, |state, cx| state.open_folder_dialog(cx));
                            })),
                    )
                    .children(active_folder.map(|folder| {
                        div()
                            .px_2()
                            .py_1()
                            .rounded(px(6.0))
                            .bg(rgb(0xD9E4DC))
                            .cursor_pointer()
                            .text_xs()
                            .child("Rename folder")
                            .id("rename-folder")
                            .on_click(cx.listener(move |_, _, _, cx| {
                                state_update(cx, |state, cx| state.open_rename_folder_dialog(folder.clone(), cx));
                            }))
                            .into_any_element()
                    })),
            )
            .child(
                div()
                    .flex_1()
                    .overflow_hidden()
                    .p_4()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .children(sections.into_iter().map(|(label, groups)| {
                        let count: usize = groups.iter().map(|(_, notes)| notes.len()).sum();
                        div()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .child(
                                div()
                                    .text_sm()
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(rgb(0x2F4F3E))
                                    .child(format!("{label} ({count})")),
                            )
                            .children(groups.into_iter().map(|(group, group_notes)| {
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_2()
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(rgb(0x70756F))
                                            .child(date_group_label(group)),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .flex_wrap()
                                            .gap_3()
                                            .children(group_notes.into_iter().map(|note| board_note_card(note, cx))),
                                    )
                            }))
                    })),
            )
    }
}

fn date_group_label(group: DateGroup) -> &'static str {
    match group {
        DateGroup::Today => "Today",
        DateGroup::Yesterday => "Yesterday",
        DateGroup::EarlierThisWeek => "Earlier this week",
        DateGroup::PreviousWeeks => "Previous weeks",
        DateGroup::Older => "Older",
    }
}

fn board_note_card(note: StickyNote, cx: &mut Context<BoardView>) -> impl IntoElement {
    let id = note.id;
    let title = note.title.clone().unwrap_or_else(|| "Untitled".into());
    let preview: String = note.document.plain_text().chars().take(90).collect();
    let created = note.created_at.format("%Y-%m-%d").to_string();
    div()
        .w(px(200.0))
        .h(px(160.0))
        .p_3()
        .flex()
        .flex_col()
        .gap_1()
        .rounded(px(10.0))
        .bg(rgb(note.appearance.background.to_gpu_rgb()))
        .overflow_hidden()
        .child(div().text_sm().font_weight(FontWeight::MEDIUM).truncate().child(title))
        .child(div().text_xs().line_clamp(3).child(preview))
        .child(
            div()
                .mt_auto()
                .flex()
                .items_center()
                .justify_between()
                .gap_1()
                .child(div().text_xs().text_color(rgb(0x6B6F6A)).child(created))
                .child(
                    div()
                        .px_2()
                        .py_1()
                        .rounded(px(5.0))
                        .bg(rgb(0x3F7D58))
                        .text_color(rgb(0xFFFFFF))
                        .text_xs()
                        .cursor_pointer()
                        .id(SharedString::from(format!("board-open-{}", id)))
                        .on_click(cx.listener(move |_, _, _, cx| {
                            state_update(cx, |state, cx| {
                                let note = {
                                    let service = state.service.lock().expect("service");
                                    service.get_note(id).ok().flatten()
                                };
                                if let Some(note) = note {
                                    state.open_note(note, cx);
                                }
                            });
                        }))
                        .child("Open"),
                )
                .child(
                    div()
                        .px_2()
                        .py_1()
                        .rounded(px(5.0))
                        .bg(rgb(0xE8EAE5))
                        .text_color(rgb(0xC52222))
                        .text_xs()
                        .cursor_pointer()
                        .id(SharedString::from(format!("board-delete-{}", id)))
                        .on_click(cx.listener(move |view, _, _, cx| {
                            state_update(cx, |state, _| {
                                let _ = state.service.lock().expect("service").delete_note(id);
                            });
                            view.refresh(cx);
                        }))
                        .child("Delete"),
                ),
        )
}

fn folder_chip(label: &str, id: Option<FolderId>, active: Option<FolderId>, cx: &mut Context<BoardView>) -> impl IntoElement {
    let selected = id == active;
    div()
        .px_2()
        .py_1()
        .rounded(px(6.0))
        .bg(if selected { rgb(0x3F7D58) } else { rgb(0xE8EAE5) })
        .text_color(if selected { rgb(0xFFFFFF) } else { rgb(0x3C4043) })
        .text_xs()
        .cursor_pointer()
        .child(label.to_string())
        .id(SharedString::from(format!("chip-{}", label)))
        .on_click(cx.listener(move |view, _, _, cx| {
            view.active_folder = id;
            view.refresh(cx);
        }))
}

// ---------------------------------------------------------------------------
// Folder naming
// ---------------------------------------------------------------------------

struct FolderNameView {
    name: String,
    folder: Option<NoteFolder>,
    focus_handle: FocusHandle,
}

impl FolderNameView {
    fn new(cx: &mut Context<Self>) -> Self {
        Self {
            name: String::new(),
            folder: None,
            focus_handle: cx.focus_handle(),
        }
    }

    fn for_folder(folder: NoteFolder, cx: &mut Context<Self>) -> Self {
        Self {
            name: folder.name.clone(),
            folder: Some(folder),
            focus_handle: cx.focus_handle(),
        }
    }

    fn create(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let name = self.name.trim().to_string();
        if !name.is_empty() {
            let folder_id = self.folder.as_ref().map(|folder| folder.id);
            state_update(cx, |state, app| {
                let mut service = state.service.lock().expect("service");
                let changed = match folder_id {
                    Some(id) => service.rename_folder(id, &name).unwrap_or(false),
                    None => service.create_folder(&name).is_ok(),
                };
                if changed {
                    drop(service);
                    state.refresh_board(app);
                }
            });
        }
        self.close(window, cx);
    }

    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        state_update(cx, |state, _| {
            *state.folder_dialog.lock().expect("folder dialog") = None;
        });
        window.remove_window();
    }
}

impl Render for FolderNameView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_3()
            .p_4()
            .bg(rgb(0xFAFAF7))
            .track_focus(&self.focus_handle)
            .child(div().text_base().font_weight(FontWeight::MEDIUM).child(if self.folder.is_some() { "Rename folder" } else { "New folder" }))
            .child(
                div()
                    .h(px(36.0))
                    .px_3()
                    .flex()
                    .items_center()
                    .rounded(px(6.0))
                    .bg(rgb(0xFFFFFF))
                    .border_1()
                    .border_color(rgb(0xD8D7D1))
                    .id("folder-name-field")
                    .on_click(cx.listener(|view, _, window, _| view.focus_handle.focus(window)))
                    .child(
                        div()
                            .text_sm()
                            .child(if self.name.is_empty() { "Folder name".to_string() } else { self.name.clone() })
                            .text_color(if self.name.is_empty() { rgb(0x9A9A9F) } else { rgb(0x25292E) }),
                    )
                    .on_key_down(cx.listener(|view, event: &KeyDownEvent, window, cx| {
                        let key = event.keystroke.key.as_str();
                        if key == "backspace" {
                            view.name.pop();
                        } else if key == "enter" {
                            view.create(window, cx);
                            return;
                        } else if key == "escape" {
                            view.close(window, cx);
                            return;
                        } else if !command_modifier(&event.keystroke.modifiers) && !event.keystroke.modifiers.alt {
                            if let Some(ch) = event.keystroke.key_char.clone() {
                                view.name.push_str(&ch);
                            }
                        }
                        cx.notify();
                    })),
            )
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap_2()
                    .child(
                        div()
                            .px_3()
                            .py_1()
                            .rounded(px(6.0))
                            .bg(rgb(0xE8EAE5))
                            .text_xs()
                            .cursor_pointer()
                            .child("Cancel")
                            .id("folder-cancel")
                            .on_click(cx.listener(|view, _, window, cx| {
                                view.close(window, cx);
                            })),
                    )
                    .child(
                        div()
                            .px_3()
                            .py_1()
                            .rounded(px(6.0))
                            .bg(rgb(0x8977F5))
                            .text_color(rgb(0xFFFFFF))
                            .text_xs()
                            .cursor_pointer()
                            .child("Create")
                            .id("folder-create")
                            .on_click(cx.listener(|view, _, window, cx| view.create(window, cx))),
                    ),
            )
    }
}

// ---------------------------------------------------------------------------
// Settings
// ---------------------------------------------------------------------------

struct SettingsView {
    settings: ApplicationSettings,
}

impl SettingsView {
    fn new(settings: ApplicationSettings) -> Self {
        Self { settings }
    }

    fn commit(&mut self, cx: &mut Context<Self>, dock_changed: bool) {
        let settings = self.settings.clone();
        state_update(cx, |state, cx| {
            let _ = state.service.lock().expect("service").update_settings(settings);
            if dock_changed {
                state.apply_dock_position(cx);
            }
        });
        cx.notify();
    }
}

fn settings_chip(
    label: &'static str,
    id: &'static str,
    active: bool,
    cx: &mut Context<SettingsView>,
    action: impl Fn(&mut SettingsView, &mut Context<SettingsView>) + 'static,
) -> impl IntoElement {
    div()
        .px_2()
        .py_1()
        .rounded(px(6.0))
        .bg(if active { rgb(0x8977F5) } else { rgb(0xE8EAE5) })
        .text_color(if active { rgb(0xFFFFFF) } else { rgb(0x3C4043) })
        .text_xs()
        .cursor_pointer()
        .child(label)
        .id(id)
        .on_click(cx.listener(move |view, _, _, cx| action(view, cx)))
}

impl Render for SettingsView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let s = &self.settings;
        div()
            .size_full()
            .flex()
            .flex_col()
            .p_4()
            .gap_2()
            .bg(rgb(0xFAFAF7))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .flex_1()
                            .h_full()
                            .flex()
                            .items_center()
                            .text_base()
                            .font_weight(FontWeight::MEDIUM)
                            .cursor_pointer()
                            .id("settings-drag")
                            .on_mouse_down(MouseButton::Left, |_, window, _| {
                                if !start_window_drag("Screen Notes Settings") {
                                    // X11 and macOS can hand the move to the window manager
                                    // or AppKit through GPUI directly.
                                    window.start_window_move();
                                }
                            })
                            .child("Settings"),
                    )
                    .child(
                        div()
                            .px_3()
                            .py_1()
                            .rounded(px(6.0))
                            .bg(rgb(0xE8EAE5))
                            .text_xs()
                            .cursor_pointer()
                            .child("Close")
                            .id("settings-close")
                            .on_click(cx.listener(|_, _, window, _| {
                                window.remove_window();
                            })),
                    ),
            )
            .child(
                div()
                    .p_3()
                    .rounded(px(8.0))
                    .bg(rgb(0xFFFFFF))
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(div().text_sm().font_weight(FontWeight::MEDIUM).child("Dock position"))
                    .child(div().text_xs().text_color(rgb(0x70756F)).child("Choose a corner; the dock is never dragged."))
                    .child(
                        div().flex().flex_wrap().gap_1()
                            .child(settings_chip("Top left", "corner-tl", s.dock_corner == DockCorner::TopLeft, cx, |view, cx| {
                                view.settings.dock_corner = DockCorner::TopLeft; view.commit(cx, true);
                            }))
                            .child(settings_chip("Top right", "corner-tr", s.dock_corner == DockCorner::TopRight, cx, |view, cx| {
                                view.settings.dock_corner = DockCorner::TopRight; view.commit(cx, true);
                            }))
                            .child(settings_chip("Bottom left", "corner-bl", s.dock_corner == DockCorner::BottomLeft, cx, |view, cx| {
                                view.settings.dock_corner = DockCorner::BottomLeft; view.commit(cx, true);
                            }))
                            .child(settings_chip("Bottom right", "corner-br", s.dock_corner == DockCorner::BottomRight, cx, |view, cx| {
                                view.settings.dock_corner = DockCorner::BottomRight; view.commit(cx, true);
                            }))
                            .child(settings_chip("Right middle", "corner-rm", s.dock_corner == DockCorner::RightCenter, cx, |view, cx| {
                                view.settings.dock_corner = DockCorner::RightCenter; view.commit(cx, true);
                            })),
                    )
                    .child(div().text_xs().text_color(rgb(0x70756F)).child("Inset"))
                    .child(
                        div().flex().gap_1()
                            .child(settings_chip("4 px", "inset-4", s.dock_offset_px <= 4.0, cx, |view, cx| {
                                view.settings.dock_offset_px = 4.0; view.commit(cx, true);
                            }))
                            .child(settings_chip("12 px", "inset-12", s.dock_offset_px > 4.0 && s.dock_offset_px < 20.0, cx, |view, cx| {
                                view.settings.dock_offset_px = 12.0; view.commit(cx, true);
                            }))
                            .child(settings_chip("24 px", "inset-24", s.dock_offset_px >= 20.0, cx, |view, cx| {
                                view.settings.dock_offset_px = 24.0; view.commit(cx, true);
                            })),
                    ),
            )
            .child(
                div()
                    .p_3()
                    .rounded(px(8.0))
                    .bg(rgb(0xFFFFFF))
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(div().text_sm().font_weight(FontWeight::MEDIUM).child("Defaults"))
                    .child(div().text_xs().text_color(rgb(0x70756F)).child("New note colour"))
                    .child(
                        div().flex().gap_1()
                            .child(settings_chip("Butter", "color-butter", s.default_note_color == NotePalette::BUTTER, cx, |view, cx| {
                                view.settings.default_note_color = NotePalette::BUTTER; view.commit(cx, false);
                            }))
                            .child(settings_chip("Lilac", "color-lilac", s.default_note_color == NotePalette::LILAC, cx, |view, cx| {
                                view.settings.default_note_color = NotePalette::LILAC; view.commit(cx, false);
                            }))
                            .child(settings_chip("Mint", "color-mint", s.default_note_color == NotePalette::MINT, cx, |view, cx| {
                                view.settings.default_note_color = NotePalette::MINT; view.commit(cx, false);
                            }))
                            .child(settings_chip("Sky", "color-sky", s.default_note_color == NotePalette::SKY, cx, |view, cx| {
                                view.settings.default_note_color = NotePalette::SKY; view.commit(cx, false);
                            }))
                            .child(settings_chip("Rose", "color-rose", s.default_note_color == NotePalette::ROSE, cx, |view, cx| {
                                view.settings.default_note_color = NotePalette::ROSE; view.commit(cx, false);
                            })),
                    )
                    .child(div().text_xs().text_color(rgb(0x70756F)).child("Font size"))
                    .child(
                        div().flex().gap_1()
                            .child(settings_chip("12", "font-12", s.default_font_size <= 12.0, cx, |view, cx| {
                                view.settings.default_font_size = 12.0; view.commit(cx, false);
                            }))
                            .child(settings_chip("13", "font-13", s.default_font_size > 12.0 && s.default_font_size < 15.0, cx, |view, cx| {
                                view.settings.default_font_size = 13.0; view.commit(cx, false);
                            }))
                            .child(settings_chip("15", "font-15", s.default_font_size >= 15.0 && s.default_font_size < 17.0, cx, |view, cx| {
                                view.settings.default_font_size = 15.0; view.commit(cx, false);
                            }))
                            .child(settings_chip("17", "font-17", s.default_font_size >= 17.0, cx, |view, cx| {
                                view.settings.default_font_size = 17.0; view.commit(cx, false);
                            })),
                    ),
            )
            .child(
                div()
                    .p_3()
                    .rounded(px(8.0))
                    .bg(rgb(0xFFFFFF))
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(div().text_sm().font_weight(FontWeight::MEDIUM).child("Behaviour"))
                    .child(div().text_xs().text_color(rgb(0x70756F)).child("Autosave delay"))
                    .child(
                        div().flex().gap_1()
                            .child(settings_chip("200 ms", "save-200", s.autosave_debounce_ms <= 200, cx, |view, cx| {
                                view.settings.autosave_debounce_ms = 200; view.commit(cx, false);
                            }))
                            .child(settings_chip("600 ms", "save-600", s.autosave_debounce_ms > 200 && s.autosave_debounce_ms < 1000, cx, |view, cx| {
                                view.settings.autosave_debounce_ms = 600; view.commit(cx, false);
                            }))
                            .child(settings_chip("1.2 s", "save-1200", s.autosave_debounce_ms >= 1000, cx, |view, cx| {
                                view.settings.autosave_debounce_ms = 1200; view.commit(cx, false);
                            })),
                    )
                    .child(
                        div().flex().flex_wrap().gap_1()
                            .child(settings_chip("Reduced motion", "reduced-motion", s.reduced_motion, cx, |view, cx| {
                                view.settings.reduced_motion = !view.settings.reduced_motion; view.commit(cx, false);
                            }))
                    )
                    .child(div().text_xs().text_color(rgb(0x70756F)).child("Marker width"))
                    .child(
                        div().flex().gap_1()
                            .child(settings_chip("Fine", "marker-fine", s.marker_width <= 3.0, cx, |view, cx| {
                                view.settings.marker_width = 2.0; view.commit(cx, false);
                            }))
                            .child(settings_chip("Medium", "marker-med", s.marker_width > 3.0 && s.marker_width < 7.0, cx, |view, cx| {
                                view.settings.marker_width = 5.0; view.commit(cx, false);
                            }))
                            .child(settings_chip("Broad", "marker-broad", s.marker_width >= 7.0, cx, |view, cx| {
                                view.settings.marker_width = 9.0; view.commit(cx, false);
                            })),
                    )
                    .child(div().text_xs().text_color(rgb(0x70756F)).child("Highlighter width"))
                    .child(
                        div().flex().gap_1()
                            .child(settings_chip("Narrow", "high-narrow", s.highlighter_width <= 11.0, cx, |view, cx| {
                                view.settings.highlighter_width = 8.0; view.commit(cx, false);
                            }))
                            .child(settings_chip("Medium", "high-med", s.highlighter_width > 11.0 && s.highlighter_width < 20.0, cx, |view, cx| {
                                view.settings.highlighter_width = 14.0; view.commit(cx, false);
                            }))
                            .child(settings_chip("Wide", "high-wide", s.highlighter_width >= 20.0, cx, |view, cx| {
                                view.settings.highlighter_width = 24.0; view.commit(cx, false);
                            })),
                    )
                    .child(div().text_xs().text_color(rgb(0x70756F)).child("Stroke opacity"))
                    .child(
                        div().flex().gap_1()
                            .child(settings_chip("Faint", "opacity-faint", s.stroke_opacity <= 0.35, cx, |view, cx| {
                                view.settings.stroke_opacity = 0.25; view.commit(cx, false);
                            }))
                            .child(settings_chip("Normal", "opacity-normal", s.stroke_opacity > 0.35 && s.stroke_opacity < 0.7, cx, |view, cx| {
                                view.settings.stroke_opacity = 0.6; view.commit(cx, false);
                            }))
                            .child(settings_chip("Solid", "opacity-solid", s.stroke_opacity >= 0.7, cx, |view, cx| {
                                view.settings.stroke_opacity = 0.85; view.commit(cx, false);
                            })),
                    ),
            )
            .child(div().text_xs().text_color(rgb(0x70756F)).child("Minimized notes are kept on the blackboard · autosave writes to local SQLite"))
    }
}

// ---------------------------------------------------------------------------
// Bootstrap
// ---------------------------------------------------------------------------

/// Per-user application data directory for the platform. Notes are local
/// files, so the location follows each OS's convention.
#[cfg(target_os = "windows")]
fn data_root() -> Option<std::path::PathBuf> {
    std::env::var_os("APPDATA").map(std::path::PathBuf::from)
}

#[cfg(target_os = "macos")]
fn data_root() -> Option<std::path::PathBuf> {
    std::env::var_os("HOME").map(|home| {
        std::path::PathBuf::from(home)
            .join("Library")
            .join("Application Support")
    })
}

#[cfg(not(any(target_os = "windows", target_os = "macos")))]
fn data_root() -> Option<std::path::PathBuf> {
    std::env::var_os("XDG_DATA_HOME")
        .map(std::path::PathBuf::from)
        .or_else(|| {
            std::env::var_os("HOME")
                .map(|home| std::path::PathBuf::from(home).join(".local").join("share"))
        })
}

fn database_path() -> std::path::PathBuf {
    match data_root() {
        Some(root) => root.join("Screen Notes").join("screen-notes.db"),
        None => std::path::PathBuf::from("screen-notes.db"),
    }
}

/// Appends one entry to `path`, creating it if needed. Returns false when
/// the file cannot be written (for example its directory is blocked).
fn append_startup_log(path: &std::path::Path, message: &str) -> bool {
    use std::io::Write;

    let unix_seconds = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .unwrap_or_default();
    let entry = format!("\n--- Screen Notes (unix_time {unix_seconds}) ---\n{message}\n");
    std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
        .and_then(|mut file| file.write_all(entry.as_bytes()))
        .is_ok()
}

/// Candidate log locations, best first: next to the database, then the
/// system temp directory. The fallback matters when the data directory
/// itself is what failed to be created.
fn startup_log_paths() -> Vec<std::path::PathBuf> {
    let mut paths = Vec::new();
    if let Some(root) = data_root() {
        paths.push(root.join("Screen Notes").join("screen-notes.log"));
    }
    paths.push(std::env::temp_dir().join("screen-notes.log"));
    paths
}

fn write_startup_log(message: &str) {
    for path in startup_log_paths() {
        if append_startup_log(&path, message) {
            return;
        }
    }
}

/// GPUI startup panics (for example no usable Direct3D device) used to kill
/// the process with the message lost on the invisible console. Record them
/// in the startup log, then run the previous hook so console builds still
/// print as before.
fn install_panic_logger() {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let payload = if let Some(text) = info.payload().downcast_ref::<&str>() {
            text.to_string()
        } else if let Some(text) = info.payload().downcast_ref::<String>() {
            text.clone()
        } else {
            "unknown panic".to_string()
        };
        let location = info
            .location()
            .map(|location| format!("{}:{}", location.file(), location.line()))
            .unwrap_or_else(|| "unknown location".to_string());
        write_startup_log(&format!("panic at {location}: {payload}"));
        previous(info);
    }));
}

pub fn run() -> Result<()> {
    install_panic_logger();
    match run_inner() {
        Ok(()) => Ok(()),
        Err(error) => {
            // A GUI-subsystem binary owns no console, so stderr alone made
            // every startup failure look like "nothing happened" when the
            // exe was double-clicked (issue #2). Log it and show it.
            let report = format!("Screen Notes failed to start: {error:#}");
            write_startup_log(&report);
            screen_notes_platform::show_error_dialog("Screen Notes", &report);
            Err(error)
        }
    }
}

fn run_inner() -> Result<()> {
    let path = database_path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let database = Database::open(&path)?;
    let service = ScreenNotesService::new(database)?;

    Application::new().with_assets(icons::IconAssets).run(|cx| {
        let state = cx.new(|_| AppState::new(service));
        cx.set_global(AppGlobal(state));

        state_update(cx, |state, cx| {
            state.open_dock(cx);
            let display = app_display(cx);
            let notes = state.service.lock().expect("service").open_notes().unwrap_or_default();
            for note in notes {
                let mut note = note;
                note.window.bounds = note.window.restore_for_display(&display);
                state.open_note(note, cx);
            }
        });
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::{build_flows, flow_text_runs};
    use gpui::FontWeight;
    use screen_notes_domain::{
        HeadingLevel, ListKind, NotePalette, RichTextDocument, TextRun, TextStylePatch,
    };

    #[test]
    fn decorators_keep_one_text_flow() {
        let mut document = RichTextDocument::from_plain_text("hi this me");
        assert_eq!(build_flows(&document).len(), 1);
        document.apply_style(
            3..7,
            &TextStylePatch {
                highlight: Some(Some(NotePalette::HIGHLIGHT)),
                ..Default::default()
            },
        );
        assert_eq!(document.runs.len(), 3);
        assert_eq!(
            build_flows(&document).len(),
            1,
            "formatting splits runs but must not add line boxes"
        );
    }

    #[test]
    fn every_decorator_keeps_the_flow_count_stable() {
        let document = RichTextDocument::from_plain_text("abc def");
        let patches = [
            TextStylePatch { bold: Some(true), ..Default::default() },
            TextStylePatch { italic: Some(true), ..Default::default() },
            TextStylePatch { underline: Some(true), ..Default::default() },
            TextStylePatch { highlight: Some(Some(NotePalette::HIGHLIGHT)), ..Default::default() },
        ];
        for patch in patches {
            let mut styled = document.clone();
            styled.apply_style(2..4, &patch);
            assert_eq!(build_flows(&styled).len(), build_flows(&document).len());
        }
    }

    #[test]
    fn list_prefix_is_emitted_once_per_flow() {
        let mut style = screen_notes_domain::TextStyle::default();
        style.list = Some(ListKind::Bullet);
        let document = RichTextDocument {
            runs: vec![
                TextRun::new("one", style.clone()),
                TextRun::new("two", style),
            ],
        };
        let flows = build_flows(&document);
        assert_eq!(flows.len(), 1);
        assert_eq!(flows[0].text, "• onetwo");
        assert_eq!(flows[0].prefix_chars, 2);
    }

    #[test]
    fn heading_size_starts_a_new_flow() {
        let mut style = screen_notes_domain::TextStyle::default();
        style.heading = Some(HeadingLevel::H1);
        let document = RichTextDocument {
            runs: vec![
                TextRun::new("Title", style),
                TextRun::new("body", screen_notes_domain::TextStyle::default()),
            ],
        };
        assert_eq!(build_flows(&document).len(), 2);
    }

    #[test]
    fn flow_runs_cover_every_byte_of_text() {
        let mut document = RichTextDocument::from_plain_text("aé🙂b");
        document.apply_style(
            1..3,
            &TextStylePatch { bold: Some(true), ..Default::default() },
        );
        let flows = build_flows(&document);
        assert_eq!(flows.len(), 1);
        let flow = &flows[0];
        let runs = flow_text_runs(flow, &(1..3), Some((2, true)));
        assert_eq!(runs.iter().map(|run| run.len).sum::<usize>(), flow.text.len());
    }

    #[test]
    fn title_editor_accepts_space_without_a_key_char() {
        let event = gpui::KeyDownEvent {
            // Windows parses space as an immutable key, so `key_char` is None.
            keystroke: gpui::Keystroke {
                modifiers: gpui::Modifiers::default(),
                key: "space".to_string(),
                key_char: None,
            },
            is_held: false,
        };
        assert_eq!(crate::key_char_for(&event).as_deref(), Some(" "));
    }

    #[test]
    fn formatting_renders_without_a_live_selection() {
        let mut document = RichTextDocument::from_plain_text("plain bold plain");
        document.apply_style(
            6..10,
            &TextStylePatch { bold: Some(true), ..Default::default() },
        );
        let flows = build_flows(&document);
        assert_eq!(flows.len(), 1);
        let runs = flow_text_runs(&flows[0], &(0..0), None);
        let bold_bytes: usize = runs
            .iter()
            .filter(|run| run.font.weight == FontWeight::BOLD)
            .map(|run| run.len)
            .sum();
        assert_eq!(
            bold_bytes, 4,
            "a bold span must render bold even when it is not selected"
        );
    }

    #[test]
    fn startup_log_appends_and_reports_unwritable_paths() {
        let path = std::env::temp_dir()
            .join(format!("screen-notes-log-test-{}.log", std::process::id()));
        let _ = std::fs::remove_file(&path);
        assert!(crate::append_startup_log(&path, "first failure"));
        assert!(crate::append_startup_log(&path, "second failure"));
        let contents = std::fs::read_to_string(&path).expect("log readable");
        assert!(contents.contains("first failure"));
        assert!(contents.contains("second failure"));
        let _ = std::fs::remove_file(&path);
        // Parent segment does not exist as a directory: must report failure
        // instead of panicking, so callers can fall back to another path.
        let blocked = path.join("child.log");
        assert!(!crate::append_startup_log(&blocked, "never written"));
    }
}

