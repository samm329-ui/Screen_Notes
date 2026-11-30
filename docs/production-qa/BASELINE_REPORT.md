# Baseline Report — Screen Notes Production UX Stabilization

Date: 2026-11-30
Repository: `D:\Screen_Notes` (no Git repository present; working tree is the baseline)
Product naming: **Screen Notes**. The supplied specification's "Octavius Studio" branding is treated as external reference material only and is not used in code or product docs.

## Observed baseline (before this stabilization pass)

| Area | Actual state |
|---|---|
| Bootstrap | `cargo build` and `cargo test --workspace` passed (55 tests before this pass). |
| Dock | Six controls rendered, but clicking controls caused a GPUI re-entrancy panic: `cannot update screen_notes_app::AppState while it is already being updated`. The app aborted, so buttons appeared dead. |
| Note card | Pastel card with custom header; header buttons, format pill buttons and dock buttons all inherited the same panic. |
| Text input | Typing worked; Ctrl+V paste depended solely on GPUI's clipboard read with no native fallback. |
| Header drag | GPUI `window_control_area(Drag)` hitboxes did not produce reliable native dragging. |
| Animation | `GenieAnimation` existed as a tested pure state machine, but runtime used a dark overlay and 380 ms window resize/move; visually read as fade/page-up, not a genie into the dock. |
| Icons | Mixed Unicode glyphs/emoji (📌, ⤢, ✎, ▭, ⌫) — inconsistent weight, not professional. |
| Persistence | SQLite schema/repositories/autosave/canonical restore existed with transactional tests; no canonical hash verification test for minimize/restore yet. |

## Root cause identified

`AppState::toggle_basket`, `toggle_board`, and `toggle_settings` called `state_update(cx, ...)` from inside methods that are themselves invoked via `state_update`. GPUI cannot lease the same entity twice; the resulting panic (`entity_map.rs:116 double_lease_panic`) aborted the process. Evidence: `RUST_BACKTRACE=1` stack showing `DockView::button` → `state_update` → `AppState` → nested `state_update`.

## Corrections applied in this pass

- Removed the three nested state updates; panel data is now read directly through `self`.
- Added native `start_window_drag` (Win32 `WM_NCLBUTTONDOWN`/`HTCAPTION`) bound to the card header.
- Added a Win32 clipboard text fallback for Ctrl+V.
- Converted Genie window movement from logical to physical pixels using per-window DPI.
- Replaced glyph icons with a single Lucide-style SVG icon registry generated through a GPUI `AssetSource`.
- Removed the dark animation overlay; lengthened genie transition to 520 ms and sharpened non-uniform squash; target is now the basket icon region instead of the whole dock.
- Introduced `docs/production-qa/` evidence structure.

## Verification status

See `DEFECT_LEDGER.md` and `FINAL_RELEASE_REPORT.md` (created as work completes). No result is claimed here without a corresponding test or runtime artifact.
