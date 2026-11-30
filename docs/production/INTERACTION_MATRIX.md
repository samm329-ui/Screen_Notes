# UX Interaction Matrix — Screen Notes

Status key: **I** implemented in code · **T** covered by deterministic test · **V** visually verified in a real session · **B** blocked/unverified.

| Control | Default | Hover | Press / Active | Result | Persistent effect | Status |
|---|---|---|---|---|---|---|
| Dock New Note | outline plus icon | surface tint | pressed tint | creates one floating note focused at cascaded position | note row + colour | I, T (service), V (pre-fix) |
| Dock Drawing tools | highlighter icon | surface tint | pressed tint | cycles focused note tool | tool preference in app state | I, B (runtime after fix) |
| Dock Folders / Blackboard | folder / grid icon | surface tint | pressed tint | toggles board window | folder membership | I, T, B |
| Dock Basket | basket icon + count badge | surface tint | pressed tint | opens drawer beside dock | none | I, B |
| Dock Settings | gear icon | surface tint | pressed tint | toggles settings window | reduced-motion setting | I, B |
| Note title / dots | bold title + three dots | — | native drag | moves window | window bounds on persist | I, B (needs runtime check) |
| Pin | outline pin, muted when off | brighter | accent state | native always-on-top | `behavior.pinned` | I, T, B |
| Expand | outline expand arrows | brighter | pressed tint | interpolates to expanded bounds | presentation mode + bounds | I, T |
| Minimize to basket | outline minus | brighter | pressed tint | genie into basket icon | lifecycle = basket, entry snapshot | I, T, B (frames pending) |
| Close | outline x | brighter | pressed tint | persists and removes window | note retained in DB | I, V (post-fix click closed one note) |
| Format pill B/I/U | outline icons on dark pill | light tint | light active fill | applies style to selection only | rich-text spans | I, T (domain), B |
| Format pill text highlight | accent icon | light tint | accent | toggles yellow highlight on selection | `TextStyle.highlight` | I, T |
| Marker / Highlighter / Eraser | outline icons | light tint | active fill | switches annotation tool | strokes on persist | I, T, V (marker) |
| Note body | pastel card, p_4, 1.6 line height | cursor | click focuses | caret/keyboard editing; wheel scroll | autosave + scroll offset | I, T, V |
| Ctrl+A/C/V/Z/B/I/U/H | — | — | — | select/copy/paste/undo/format | rich text + autosave | I (clipboard has native fallback), T (domain), B (paste runtime) |

## Known gaps against the supplied specification

- Contextual selection toolbar (appears on selection, positions above/below, dismissed with Escape) is **not implemented**; the pill is persistent for now.
- Right-click context menus for text and note management are **not implemented**.
- Dock hover expansion/labels and reveal animation are **not implemented** (dock is a compact static utility).
- Delete, duplicate, move-to-folder, export actions are not exposed from the note header.
- Hover/focus/pressed state matrix for every control still needs a visual regression sheet at 100/125/150/200% scaling.
