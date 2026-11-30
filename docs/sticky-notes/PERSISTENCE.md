# Persistence — Screen Notes

Implemented in `crates/screen-notes-storage` (SQLite via `rusqlite` with bundled SQLite).

## Schema
Versioned with `PRAGMA user_version` and forward-only migrations. Version 1 creates `notes`, `folders`, `settings`, `note_previews` and a `created_at` index. `notes` stores JSON columns for document, strokes, highlights, appearance, window state, presentation, behaviour, organisation and basket entry; lifecycle and timestamps are relational columns.

## Behaviour
- All writes go through transactions; `save_note` upserts by immutable note id so reopening never duplicates a note.
- `Database::open(path)` runs migrations idempotently. Crash consistency is provided by SQLite transactions; the database is authoritative even if a thumbnail cache is missing (`preview_is_current` only invalidation metadata).
- Folder deletion unfiles notes in the same transaction; `created_at` is never modified.
- `ApplicationSettings` are stored as a single JSON row.

## Autosave
`ScreenNotesService::queue_change` writes through the repository and marks the note dirty; `flush` coalesces pending writes and reports `SaveState::Saved` or `Failed` from actual outcomes. UI save badge is derived from that state.

## Tests
10 persistence tests and 6 service tests cover create/reopen, edit/format/stroke/erase round-trips, move/resize, minimize/restore, folder safety, preview invalidation, settings, migration idempotence and autosave state.

## Storage location
`%APPDATA%\Screen Notes\screen-notes.db` on Windows.
