# Feature Status — Screen Notes

| Feature | Status | Evidence / note |
|---|---|---|
| Compact 3-control dock (New note, Blackboard, Settings) | Implemented+Verified | `40-dock-three.png`; folder and drawing-tool controls removed per request |
| Smooth dock hover expansion, inline labels, no vertical flicker | Implemented+Verified | `25-dock-expand-frames.png` (pre-reduction); debounced collapse + eased width |
| Dock height reduced to 180 logical px | Implemented | `window_bounds` reports 170×188 physical |
| Settings card opens/toggles/closes like Blackboard | Implemented+Verified | `sn-settings-check.ps1`: open=1, after Close=0, app still running |
| Settings options: dock corner/inset, colours, font size, autosave, stroke width/opacity, reduced motion | Implemented | `41-settings-open.png` |
| Blinking caret, glyph-level mouse selection, keyboard caret movement | Implemented+Verified | `crop-10-caret-a/b.png`, `crop-20-pasted.png`, `crop-21-selection.png` |
| Formatting toggles (bold/italic/underline/highlight) with active state, applies to selection or pending style | Implemented+Verified | `crop-51-bold-typed.png` shows bold text and active Bold icon |
| Vertical scroll in card | Implemented | document wrapped in `.top(-scroll)` inside clipped content |
| Card resize grip (bottom-right) | Implemented | 24×24 hit area, DPI-correct `window.resize`, bounds persisted |
| Card expand / minimize / close header controls | Implemented | 28×28 buttons; Genie now 320 ms + 60 ms settle; verified minimize removes window |
| Hold-to-straighten marker/highlighter (1 s) | Implemented | `straighten_watch_loop` |
| Blackboard refreshes immediately when a note is created/minimized | Implemented | `AppState::refresh_board` |
| Folder creation with typed name + Create/Cancel dialog | Implemented | `FolderNameView`; Board `+ Folder` opens it instead of creating "New folder" |
| Basket dock control and drawer | Removed | minimized notes remain on the blackboard |
| Contextual selection toolbar | Gap | persistent format pill |
| Right-click menus, reverse Genie restore, 100/500-note stress, installer, true 60 fps capture | Gap / blocked | documented environment limits |
