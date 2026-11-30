# Window Management — Screen Notes

Implemented in `crates/screen-notes-platform` and `crates/screen-notes-app`.

## Architecture
Each open note is its own GPUI window (`cx.open_window`), not a screen-covering overlay. The dock and each panel (basket, board, settings) are separate GPUI windows. Only the visible card region receives input; the rest of the desktop remains interactive.

## Verified behaviour
- `WindowOptions` supplies bounds, native title (unique note UUID) and `WindowKind::PopUp` for the dock. Bounds are derived from `App::displays()` so display scaling does not cause GPUI to reject them as off-screen.
- Window-to-note mapping is held in `AppState.note_windows` (`NoteId -> WindowHandle<NoteView>`).
- `WindowRect::clamp_to` and `NoteWindowState::restore_for_display` enforce safe restoration after display changes.
- Always-on-top: `screen_notes_platform::set_always_on_top` locates the window by its unique title and calls Win32 `SetWindowPos(HWND_TOPMOST / HWND_NOTOPMOST)`.
- `move_window` positions a window during the Genie animation using the same title lookup.

## Known limitations
- Runtime DPI virtualization on the test machine made automated clicks on header buttons unreliable; toolbar interactions were verified by real screenshots.
- GPUI 0.2.2 exposes no public method to change `WindowKind` after creation. Pin toggling uses the native `SetWindowPos` path; notes are also created with `PopUp` kind when already pinned at restore.
- Multi-monitor placement is clamped to the primary display in this phase; per-monitor persistence is represented in the model (`monitor_id`) but not fully driven by a monitor picker.
