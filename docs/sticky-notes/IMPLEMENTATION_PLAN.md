# Implementation Plan — Screen Notes

**Status legend:** `done` · `in progress` · `todo` · `blocked`
**Rule:** a feature is not reported as complete on compilation alone; it must have a focused test and, where a real GUI is available, runtime evidence.

## Phase 0 — Repository and architecture

| Step | Status | Evidence |
|---|---|---|
| Inspect repository, toolchain and dependencies | done | `REPOSITORY_AUDIT.md` |
| Resolve stack and naming contradictions with user | done | User decision: Rust + GPUI, name "Screen Notes" |
| Write audit / architecture / plan / test strategy | in progress | This document and siblings |
| Compile and run minimal GPUI native window | in progress | `cargo build` feasibility spike |
| Verify GPUI 0.2.2 APIs against downloaded crate source | todo | Required before writing UI code |

## Phase 1 — Native application foundation

| Step | Status |
|---|---|
| Cargo workspace and crate boundaries | todo |
| Application bootstrap, logging, shutdown | todo |
| Dock window with six controls and basket badge | todo |
| Native window abstraction and display geometry | todo |
| Settings persistence and dock position restore | todo |

## Phase 2 — Sticky-note engine

| Step | Status |
|---|---|
| Per-note GPUI window creation and identity mapping | todo |
| Move, resize, focus, minimize and restore windows | todo |
| Window state persistence and safe display-change restoration | todo |

## Phase 3 — Editing engine

| Step | Status |
|---|---|
| `RichTextDocument` / `TextRun` model and serialization | todo |
| Text entry, clipboard, selection | todo |
| Formatting commands (bold/italic/underline/strike/font/size/colour/alignment/lists/headings) | todo |
| Contextual selection toolbar with range-only application | todo |
| Undo / redo | todo |

## Phase 4 — Drawing engine

| Step | Status |
|---|---|
| Vector stroke and highlight models | todo |
| Highlighter, marker, eraser tools scoped to note content | todo |
| Document-coordinate clipping and scroll coupling | todo |
| Stroke undo and persistence | todo |

## Phase 5 — Persistence

| Step | Status |
|---|---|
| SQLite schema and versioned migrations | todo |
| Repository implementations and debounced autosave | todo |
| Accurate save-state reporting | todo |
| Crash/interruption recovery tests | todo |

## Phase 6 — Pinning and animation

| Step | Status |
|---|---|
| Windows always-on-top adapter | todo |
| Genie minimize / restore state machines and interpolation | todo |
| Expand / restore-size | todo |
| Interruption, reduced-motion and display-change handling | todo |

## Phase 7 — Basket

| Step | Status |
|---|---|
| Minimized-note entries with full state preservation | todo |
| Basket drawer, previews, count, restore and delete | todo |

## Phase 8 — Folders and blackboard

| Step | Status |
|---|---|
| Folder CRUD and note assignment | todo |
| Chronological grouping and search | todo |
| Rendered previews with versioned cache | todo |
| Exact canonical note restoration | todo |

## Phase 9 — Visual polish

| Step | Status |
|---|---|
| Compact dock, note cards, typography, iconography, shadows | todo |
| Reference-image comparison checklist | todo |

## Phase 10 — Production readiness

| Step | Status |
|---|---|
| Complete test suite and runtime verification | todo |
| Performance measurement | todo |
| Packaging instructions and final report | todo |

## Execution order rationale

Domain and storage are built first because every other subsystem depends on note identity and exact restoration. Animation is built as a pure state machine so it can be tested without a GUI. GPUI views are added last, on top of tested services, so UI code stays thin. This prevents "attractive but hollow" screens.

## Final status summary (2026-11-30)

- Phase 0: complete — repository audited, GPUI 0.2.2 build proven, APIs verified from crate source, native launch and screenshot captured.
- Phases 1–5: implemented with 55 passing tests; dock, note windows, editing, drawing, persistence and restart restoration verified live.
- Phase 6: state machine and Win32 pin code implemented; runtime animation/pin not visually verified.
- Phase 7–8: basket, folders and board implemented in code and wired; live UI verification blocked by DPI-related scripted-click issues.
- Phase 9–10: partial — build/test/runtime evidence captured; installer and full visual acceptance not completed.

See `FINAL_IMPLEMENTATION_REPORT.md` for the honest feature-by-feature status.
