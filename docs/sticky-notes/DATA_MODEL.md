# Data Model — Screen Notes

Implemented in `crates/screen-notes-domain`. All types derive Serde traits and contain no GPUI/Windows/SQLite types.

| Type | Purpose |
|---|---|
| `StickyNote` | Canonical note record: immutable UUID, optional title, document, strokes, highlights, appearance, window state, presentation state, behaviour, organisation, lifecycle, basket entry, timestamps, revision. |
| `RichTextDocument` / `TextRun` / `TextStyle` / `TextStylePatch` | Mixed-format text stored as runs with character-offset ranges. Supports range-only style patches, splice and split. |
| `DrawingStroke` / `HighlightRegion` / `Point` | Vector annotations in document coordinates. Stroke fields: id, tool, colour, width, opacity, points, layer, content region. Erasing splits strokes into surviving segments. |
| `NoteWindowState` / `NotePresentationState` / `WindowRect` | Persisted geometry, monitor id, scale factor, expanded/normal bounds and scroll offset. |
| `NoteAppearance` / `NoteBehavior` / `NoteOrganization` | Separate visual, pin and folder properties. |
| `BasketEntry` | Minimized state snapshot: previous bounds, scroll, folder, basket target, timestamp. |
| `NoteFolder` / `NoteCollection` | Folder CRUD and domain queries. Folder deletion unfiles notes without deleting them. |
| `ApplicationSettings` | Dock edge/offset, reduced motion, default colour, autosave debounce, basket badge. |
| `DateGroup` | Chronological grouping (Today … Older) derived from immutable `created_at`. |

Key invariant: lifecycle, presentation, organisation and pinning are independent fields. Reopening a canonical record restores all of them; previews are caches only.
