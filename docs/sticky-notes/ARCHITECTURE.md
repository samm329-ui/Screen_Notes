# Architecture — Screen Notes

**Status:** Phase 0 design baseline. Component status is tracked in `IMPLEMENTATION_PLAN.md`.

## 1. Architectural objective

A compact native Windows sticky-notes workspace with three visual surfaces — a right-edge dock, independent floating note windows, and a chronological saved-note board — plus a basket integrated into the dock. The domain and persistence core must be reusable by a future native mobile client; desktop windowing and GPUI rendering must remain replaceable presentation adapters.

## 2. Layered structure

```
                    +-----------------------------------+
                    |  screen-notes (binary)            |
                    |  application bootstrap / lifecycle|
                    +------------------+----------------+
                                       |
        +------------------------------+------------------------------+
        |                              |                              |
+-------v--------+            +--------v--------+            +---------v--------+
| screen-notes-  |            | screen-notes-   |            | screen-notes-    |
| app (GPUI)     |            | platform        |            | animation        |
| dock, notes,   |<---------->| Windows native  |<---------->| Genie state      |
| editing, board |            | window adapter  |            | machine          |
+-------+--------+            +-----------------+            +-----------------+
        |
+-------v--------+            +-----------------+
| screen-notes-  |<---------->| screen-notes-   |
| services       |            | storage         |
| app use cases  |            | SQLite + schema |
+----------------+            +-----------------+
        |
+-------v--------+
| screen-notes-  |
| domain         |
| models, rules  |
+----------------+
```

Dependency direction is strictly inward: `app -> services -> domain`; `services -> storage -> domain`; `app -> platform/animation -> domain`. Domain types never import GPUI, Windows, or SQLite types.

## 3. Crate responsibilities

| Crate | Responsibility | Depends on |
|---|---|---|
| `screen-notes-domain` | `StickyNote`, `RichTextDocument`, `TextRun`, `DrawingStroke`, `HighlightRegion`, `NoteWindowState`, `NotePresentationState`, `BasketEntry`, `NoteFolder`, `NoteCollection`, `ApplicationSettings`; lifecycle state machine types; pure rules (chronological grouping, clipping, hit-testing geometry). | serde, uuid, chrono |
| `screen-notes-storage` | SQLite schema, versioned migrations, repository implementations, debounced autosave writer, crash-safe transactions, thumbnail cache invalidation metadata. | domain, rusqlite (bundled), serde_json |
| `screen-notes-services` | Use cases: create/edit/note lifecycle, pin, minimize/restore, folder assignment, board queries, exact restoration. Permission-boundary types for future LLM/MCP access. | domain, storage, animation |
| `screen-notes-platform` | Per-OS window backends behind one title-addressed API: Win32 (`FindWindowW`/`SetWindowPos`), X11/EWMH, and Cocoa. Native window lookup, always-on-top, geometry, DPI/scale conversion, pointer state and clipboard. Unsupported capabilities report failure instead of being simulated. | domain, windows, x11rb, cocoa |
| `screen-notes-animation` | Deterministic animation state machines for minimize, restore, expand and restore-size. Pure interpolation/geometry so it is unit-testable without a GUI. | domain |
| `screen-notes-app` | GPUI windows and views: dock, note window, formatting toolbar, drawing surface, basket drawer, board. Maps domain events into GPUI `cx.notify()` updates. | gpui, domain, services, platform, animation |
| `screen-notes` (root binary) | Application bootstrap, global state, shutdown, logging. | all |

## 4. Key design decisions

### 4.1 Canonical note identity
A note is identified by an immutable UUID created at first creation. Reopening a board preview or restoring from the basket loads the **same** canonical record; previews are derived caches, never sources of truth. Moving a note into a folder or minimizing it never creates a new record and never changes `created_at`.

### 4.2 Separation of state dimensions
Lifecycle (`Open`, `Minimizing`, `InBasket`, `Restoring`, `Deleted`), presentation (`Normal`/`Expanded`, position, scroll), organization (`Unfiled`/folder, board grouping) and the pin flag are independent fields. A note may be pinned, filed, open and autosaved simultaneously. This is the central invariant behind exact restoration.

### 4.3 Rich text and annotations
Rich text is a sequence of `TextRun`s with style attributes, not flattened text. Highlights and marker strokes are stored as vector point lists with colour, width, opacity, tool type, layer order and content-region association. Document-local coordinates (not screen pixels) are used, so scrolling moves text and annotations together and clipping is computed against the content surface.

### 4.4 Native windows
Each open note is its own GPUI window (`cx.open_window`), not a transparent full-screen overlay. The dock is a separate small window. This preserves normal desktop hit-testing: only the visible card region receives input. Window-to-note identity mapping is held by the services layer. Always-on-top is delegated to the platform adapter: Win32 applies `HWND_TOPMOST` after locating the window by its unique title token, X11 sends `_NET_WM_STATE_ABOVE` to the window manager, and Cocoa sets the window level. If GPUI does not expose a native handle, the adapter locates the window by title. Unavailable capabilities are reported as platform limitations, never simulated.

### 4.5 Genie animation
The animation is a state machine with explicit start/current/target geometry and a completion event that triggers window destruction only after the final frame. Animation geometry, live window geometry and persisted note geometry are separate values. Reduced-motion short-circuits to an immediate state transition. Interruption restores persistent state without destroying the note.

### 4.6 Persistence and autosave
SQLite with a `schema_version` table and forward migrations. All writes go through a single repository with transactions; a debounce coalesces high-frequency edits but a flush is guaranteed on lifecycle events. Save state (`Saving` / `Saved` / `Failed`) is derived from transaction outcomes, never set optimistically. Thumbnails are versioned caches invalidated by a content/appearance revision counter.

### 4.7 Mobile and integration boundaries
`screen-notes-domain`, `screen-notes-services`, `screen-notes-storage` and `screen-notes-animation` contain no desktop-only APIs and are reusable by a future mobile client. `screen-notes-platform` keeps every native call behind one title-addressed API with a module per operating system, so a mobile client can add its own module without touching the core. Always-on-top is a desktop capability and is never assumed by the core.

Future LLM/API/MCP access is expressed as versioned request/response types in `screen-notes-services` behind a permission object that separates read, selected-note, selected-folder, create, modify and delete rights. No integration is required for core note taking.

## 5. Runtime flow

1. Bootstrap initializes logging, storage, migrations, settings and the platform adapter.
2. Restore open notes, pinned states, basket entries and folders from SQLite.
3. Open the dock window; open one window per restored note.
4. User actions dispatch into services; services mutate domain state and enqueue autosave.
5. GPUI views render from domain state via `cx.notify()`.
6. Shutdown flushes pending saves and persists window geometry.

## 6. Verification boundaries

- **Domain / storage / animation / services:** deterministic unit and integration tests, runnable headless.
- **Platform:** compile-time and unit tests for pure geometry/conversion functions; live always-on-top requires a desktop session.
- **GPUI app:** compile verification plus runtime launch; screenshots require display capture support in the execution environment.
