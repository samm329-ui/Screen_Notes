# Architecture — Screen Notes

Layers (dependencies point inward only):

```
screen-notes-app      GPUI views: dock, note windows, basket, board, settings, icons
        |
screen-notes-services use cases: create/edit/minimize/restore/pin/folders, save queue
        |
screen-notes-storage  SQLite schema, migrations, transactional repositories
        |
screen-notes-domain   pure Serde models: notes, rich text, strokes, geometry, lifecycle
```

`screen-notes-animation` is a pure state machine depending only on domain geometry.
`screen-notes-platform` owns all Win32 calls: display geometry, topmost, movement, drag cursor, clipboard fallback.

Native window integration:
- Each sticky note is its own GPUI window with a custom (hidden OS title bar) header. Window title still carries the note UUID for Win32 lookup.
- `WindowOptions` bounds come from `App::displays()` (logical pixels) to avoid DPI rejection.
- Pin uses `SetWindowPos(HWND_TOPMOST)`; drag uses global cursor tracking plus `move_window`, which converts logical→physical pixels via `GetDpiForWindow`.

Persistence is authoritative in SQLite (`%APPDATA%\Screen Notes\screen-notes.db`); animations never own note data.

Mobile/LLM boundaries are documented in `docs/sticky-notes/MOBILE_PORTABILITY.md` and `LLM_MCP_INTEGRATION.md`.
