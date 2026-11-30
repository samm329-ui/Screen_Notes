# Final Release Report — Screen Notes

Date: 2026-11-30. Status: **not a production release**. No P0 defects remain known; several P1 items are open.

## Commands
```
cargo build
cargo test --workspace
cargo run
```
`cargo test --workspace` → **58 passed, 0 failed**. `cargo build` → exit 0.

## Latest changes
- Dock reduced to three controls; folder and drawing-tool controls removed per user request. Height cut from 420 to 180 logical px.
- Settings card now toggles like the Blackboard and has a working Close button without crashing the app.
- Bold/italic/underline/highlight toggle active state and style either a selection or subsequently typed text (verified with bold).
- Card scroll now actually offsets clipped document content; new 24×24 resize grip persists bounds.
- Header buttons enlarged to 28×28; Genie reduced to 320 ms + 60 ms settle.
- Blackboard refreshes when notes are created/minimized; `+ Folder` opens a named-folder dialog.

## Evidence
`docs/production-qa/screenshots/` and `docs/production/qa/` contain caret on/off frames, paste and selection frames, dock expansion frames, settings and board screenshots, and Genie logs. `crop-51-bold-typed.png` proves formatting; `sn-settings-check.ps1` run proved Settings open/close with the app still running.

## Open items
Contextual selection toolbar, right-click menus, reverse Genie restore, multi-monitor/DPI sweep, 100/500-note stress, installer, true 60 fps capture. Frame evidence is full-screen capture, not a precise frame-timing measurement.

Product name remains **Screen Notes**.
