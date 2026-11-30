<div align="center">

# 🗒️ Screen Notes

**A compact, native Windows sticky-notes workspace — built in Rust with GPUI.**

![Language](https://img.shields.io/badge/language-Rust-orange?style=for-the-badge&logo=rust)
![Platform](https://img.shields.io/badge/platform-Windows-0078D6?style=for-the-badge&logo=windows)
![UI](https://img.shields.io/badge/UI-GPUI-6f42c1?style=for-the-badge)
![Storage](https://img.shields.io/badge/storage-SQLite-003B57?style=for-the-badge&logo=sqlite)
![License](https://img.shields.io/badge/license-MIT-green?style=for-the-badge)
![Status](https://img.shields.io/badge/status-experimental-yellow?style=for-the-badge)

> Small notes. Big focus. A right-edge dock, independent floating cards, and a
> chronological board — all native, all yours, all local.

</div>

---

## 📑 Table of Contents

- [✨ Features](#-features)
- [🎯 Project Scope](#-project-scope)
- [🏗️ Architecture](#️-architecture)
- [📋 Requirements](#-requirements)
- [🚀 Installation](#-installation)
- [🧭 Quick Start](#-quick-start)
- [⚙️ Configuration & Data](#️-configuration--data)
- [✅ Testing](#-testing)
- [📚 Documentation](#-documentation)
- [🗺️ Roadmap & Known Limitations](#️-roadmap--known-limitations)
- [🤝 Contributing](#-contributing)
- [📄 License](#-license)
- [🏷️ GitHub Repository Metadata](#️-github-repository-metadata)

---

## ✨ Features

- **Compact right-edge dock** — three controls (New note, Blackboard, Settings)
  with smooth hover expansion and inline labels.
- **Independent floating notes** — each note is its own native GPUI window,
  always-on-top capable, movable, resizable, and persistent across restarts.
- **Rich text editing** — bold, italic, underline and highlight, with a blinking
  caret, glyph-level mouse selection, keyboard caret movement and clipboard support.
- **Vector annotations** — marker, highlighter and eraser with document-coordinate
  strokes that scroll with the content.
- **Smart minimize ("Genie")** — deterministic minimize/restore animation state
  machine with interruption and reduced-motion support.
- **Folders & Blackboard** — create folders, group notes chronologically, and
  restore the *exact* canonical note from a preview.
- **Reliable autosave** — SQLite with versioned migrations, debounced writes,
  transactional repositories and accurate `Saving / Saved / Failed` states.
- **Layered for portability** — the domain, services, storage and animation
  crates contain no desktop-only APIs, paving the way for a future mobile client.

---

## 🎯 Project Scope

### In scope

| Area | Included |
|---|---|
| Platform | Native Windows desktop application |
| UI | GPUI dock, floating note windows, formatting controls, drawing surface, board, settings |
| Data | Local SQLite persistence, migrations, autosave, crash-safe writes |
| Editing | Rich text ranges, vector strokes, highlights, clipboard, undo/redo |
| Organization | Folders, chronological grouping, exact note restoration |
| Animation | Genie minimize/restore, expand, reduced-motion, interruption |
| Integration boundary | Versioned LLM/MCP request/response types behind a permission object (architecture only) |

### Out of scope (for this release)

- An installer / packaged distribution (build from source instead).
- A floating contextual selection toolbar (formatting is keyboard/range-API driven).
- Full visual verification of every advanced UI path in automated environments.
- Mobile client implementation — only the reusable layering is in place.
- Any cloud sync or account system; notes stay local on your machine.

---

## 🏗️ Architecture

Dependencies point strictly inward: `app → services → domain`, `services → storage → domain`,
and `app → platform / animation → domain`. Domain types never import GPUI, Windows or SQLite.

| Crate | Responsibility |
|---|---|
| `screen-notes-domain` | Canonical note models, rich-text ranges, vector annotations, geometry, lifecycle, folders, settings |
| `screen-notes-storage` | SQLite schema, migrations, transactional repositories, debounced autosave, cache invalidation |
| `screen-notes-services` | Use cases: create/edit/minimize/restore/pin/folder, permission boundary for future integrations |
| `screen-notes-animation` | Deterministic Genie/expand state machines, interpolation, interruption, reduced motion |
| `screen-notes-platform` | Win32 window handles, always-on-top, display geometry, DPI-aware coordinate conversion |
| `screen-notes-app` | GPUI windows and views: dock, note card, editor, drawing surface, board, settings |
| `screen-notes` | Root binary: bootstrap, global state, shutdown, logging |

---

## 📋 Requirements

- **Rust** — stable toolchain (edition 2021). Install via [rustup](https://rustup.rs/).
- **Windows 10/11** — the platform adapter uses Win32 APIs.
- **Cargo** — ships with Rust. Dependencies are resolved from `Cargo.lock`.
- No external database server is needed; SQLite is bundled.

---

## 🚀 Installation

```powershell
# 1. Clone the repository
git clone https://github.com/samm329-ui/Screen_Notes.git
cd Screen_Notes

# 2. Build (release is optimized; debug is also verified)
cargo build --release

# 3. Run the deterministic test suite
cargo test --workspace

# 4. Launch the app
cargo run --release
```

For a faster development loop:

```powershell
cargo build
cargo run
```

---

## 🧭 Quick Start

1. Launch the app — a compact dock appears at the right edge of your screen.
2. Click **New note** to create a floating card over any application.
3. Type directly in the card; use **Ctrl+B / Ctrl+I / Ctrl+U** for formatting.
4. Pick the marker or highlighter tool to draw on the card.
5. Minimize a card to send it to the board; open **Blackboard** to browse and restore notes.
6. Use **Settings** to change dock corner/inset, colours, font size, autosave, stroke settings and reduced motion.

---

## ⚙️ Configuration & Data

- Database: `%APPDATA%\Screen Notes\screen-notes.db`
- The database and schema are created automatically on first launch, with forward migrations.
- Window geometry, settings, folders and note state are all persisted locally.
- Set reduced motion in Settings if you prefer instant state transitions.

---

## ✅ Testing

```powershell
# All deterministic unit + integration tests (headless)
cargo test --workspace

# Build check only
cargo check --workspace
```

The suite covers note identity, timestamp preservation, folder-deletion safety,
rich-text ranges, Unicode offsets, vector stroke serialization, partial erasing,
basket round-trips, window clamping, animation geometry, interruption, reduced
motion, autosave flow and migration idempotence.

---

## 📚 Documentation

- `docs/sticky-notes/ARCHITECTURE.md` — layered design and key decisions
- `docs/sticky-notes/IMPLEMENTATION_PLAN.md` — phased plan and final status
- `docs/sticky-notes/FINAL_IMPLEMENTATION_REPORT.md` — honest feature-by-feature report
- `docs/sticky-notes/DATA_MODEL.md`, `PERSISTENCE.md`, `WINDOW_MANAGEMENT.md`,
  `ANIMATION_ENGINE.md`, `MOBILE_PORTABILITY.md`, `LLM_MCP_INTEGRATION.md`
- `docs/production/` and `docs/production-qa/` — production and QA reports

---

## 🗺️ Roadmap & Known Limitations

- Advanced UI paths (always-on-top, Genie animation, board/basket visuals) are
  implemented and unit-tested but were not fully visually verified in automation.
- Windows DPI virtualization made some scripted header-button clicks unreliable.
- A contextual selection toolbar and installer are not yet included.
- LLM/MCP access is an architectural boundary, not an active integration.

See `docs/sticky-notes/FINAL_IMPLEMENTATION_REPORT.md` for the full, honest status.

---

## 🤝 Contributing

Contributions are welcome. Please keep changes within the layered architecture,
add focused tests for behaviour changes, and avoid claiming a feature complete
on compilation alone — runtime evidence matters.

```powershell
git checkout -b feature/your-change
cargo test --workspace
git commit -m "feat: describe your change"
git push -u origin feature/your-change
```

---

## 📄 License

Distributed under the **MIT License**. See `LICENSE` for details (or the `license`
field in `Cargo.toml`).

---

## 🏷️ GitHub Repository Metadata

**Suggested repository description:**

> A compact native Windows sticky-notes workspace built in Rust + GPUI, with rich text, vector drawing, folders, autosave and exact note restoration.

**Suggested topics / tags:**

`rust` · `rust-lang` · `gpui` · `sticky-notes` · `desktop-app` · `windows` ·
`productivity` · `notes` · `sqlite` · `native` · `text-editor` · `drawing` · `todo`

Set them from the CLI (requires `gh auth login` once):

```powershell
gh repo edit samm329-ui/Screen_Notes `
  --description "A compact native Windows sticky-notes workspace built in Rust + GPUI, with rich text, vector drawing, folders, autosave and exact note restoration." `
  --add-topic rust --add-topic rust-lang --add-topic gpui --add-topic sticky-notes `
  --add-topic desktop-app --add-topic windows --add-topic productivity `
  --add-topic notes --add-topic sqlite --add-topic native --add-topic text-editor `
  --add-topic drawing --add-topic todo
```

---

<div align="center">

Built with 🦀 Rust + GPUI. Notes stay local. Focus stays yours.

</div>
