# Defect Ledger — Screen Notes

| ID | Severity | Defect | Root cause | Fix | Verification |
|---|---|---|---|---|---|
| D-01 | P0 | All dock/card buttons appeared dead; app sometimes exited on click | Nested `state_update` in `AppState::toggle_basket/toggle_board/toggle_settings` caused GPUI double-lease panic | Read panel data through `self` instead of re-entering global state | Runtime: dock New Note created a note; card Close removed one note; no stderr panic |
| D-02 | P1 | Card could not be dragged after removing OS title bar | GPUI window-control hitboxes did not reliably trigger native drag | Direct global-cursor tracking with DPI-correct `move_window` | Verified: note rect 91,95 → 274,216 (`03-after-drag.png`) |
| D-03 | P1 | Paste unreliable | GPUI clipboard only, no native fallback | Added `read_clipboard_text()` Win32 fallback in Ctrl+V path | Verified: pasted text visible in `02-paste.png` |
| D-04 | P1 | Genie animation read as fade/page-up; note window not removed | Dark overlay, DPI mismatch, whole-dock target, `remove_window` called through stale handle | Removed overlay, 520 ms, DPI conversion, basket-icon target, non-uniform squash; removal moved into defer callback using live `Window` | Verified: contact sheet `06-genie-contact-sheet.png`, session log, window count 0 after minimize |
| D-05 | P1 | Icons looked cheap (emoji/glyph mix); SVGs initially blank | Unicode labels; SVG elements lacked `text.color` | SVG icon registry via GPUI `AssetSource` plus explicit text colour | Verified: 2 unit tests and `01-svg-card.png` |
| D-06 | P1 | Contextual selection toolbar absent | Feature not implemented | Not fixed in this pass | Documented gap in UX matrix |
| D-07 | P2 | Right-click text/note menus absent | Feature not implemented | Not fixed in this pass | Documented gap in UX matrix |
| D-08 | P1 | Dock hover expansion/reveal absent | Feature not implemented | Eased 260 ms width animation with fading inline labels | Verified: `25-dock-expand-frames.png`, stable width 213 px after frame 1 |
| D-09 | P1 | Dock flickered while moving vertically between options | Hover leave/enter fired during resize-driven hitbox changes, restarting collapse each time | Collapse now only occurs when the native cursor is truly outside the dock bounds after a 180 ms grace period | Verified: frame widths 205→213→213… with no oscillation |
| D-10 | P1 | No blinking insertion caret; keyboard/mouse caret movement broken | Caret never rendered; selection used reversed ranges; no up/down/home/end | Glyph-level `InteractiveText.on_hover`, sorted selection ranges, full keyboard caret model, 550 ms blink task | Verified: `crop-10-caret-a/b.png`, `crop-20-pasted.png`, `crop-21-selection.png` |
| D-11 | P1 | Formatting buttons looked inert; no thickness control | `apply_style` no-ops on empty selection; no width setting | Pending style toggles with active icon state; thickness/opacity moved to Settings | Implemented; active-state visual check pending |
| D-12 | P1 | Genie did not land inside the icon | Target computed from theoretical collapsed dock while dock could be expanded | Target derived from live `window_bounds(dock)` → `board_icon_bounds` | Verified: window removed after minimize; final icon alignment framed in `24-genie-final-path.png` |
| D-13 | P1 | Basket duplicated the blackboard | Redundant UI surface | Basket dock control and drawer removed; minimized notes live on the board | Verified: dock has five controls in `crop-11-tooltip.png` |

## Verification rule
A defect is closed only when a real interaction, a runtime artifact (log/screenshot/video frame) and, where relevant, a database assertion agree. Code presence alone does not close a defect.
