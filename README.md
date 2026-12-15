<p align="center">
  <img src="assets/logo.png" alt="Screen Notes logo: a black rounded square holding a yellow sticky note with a mint highlight stripe and a pen nib" width="96" height="96">
</p>

# Screen Notes

A compact, native sticky-notes workspace for Windows, Linux and macOS, built in Rust with GPUI. Notes live on your machine, stay instantly accessible, and restore exactly where you left them.

![Rust](https://img.shields.io/badge/language-Rust-orange)
![Windows](https://img.shields.io/badge/platform-Windows-0078D6)
![Linux](https://img.shields.io/badge/platform-Linux-FCC624)
![macOS](https://img.shields.io/badge/platform-macOS-000000)
![GPUI](https://img.shields.io/badge/UI-GPUI-6f42c1)
![SQLite](https://img.shields.io/badge/storage-SQLite-003B57)
![License](https://img.shields.io/badge/license-MIT-green)
![Status](https://img.shields.io/badge/status-experimental-yellow)
[![Latest release](https://img.shields.io/github/v/release/samm329-ui/Screen_Notes)](https://github.com/samm329-ui/Screen_Notes/releases/latest)

![Screen Notes running over a GitHub repository page: a yellow note titled About and a lilac note both float above the browser, with the compact dock on the right edge of the desktop](docs/images/overview.png)

## Why Screen Notes

Most note apps take over your screen or live in a browser tab. Screen Notes is deliberately small: a dock at the edge of your desktop, independent floating cards you can drop over any application, and a board that remembers everything in order. It is a real native desktop program, built on a layered architecture that keeps note identity, persistence, and animation testable without a GUI.

## Features

- Compact right-edge dock with New note, Blackboard, and Settings, plus smooth hover expansion and inline labels.
- Independent floating note windows: movable, resizable, always-on-top capable, and restored to their exact position across restarts.
- Rich text editing with bold, italic, underline, and highlight, plus a blinking caret, glyph-level selection that includes the last dragged word, keyboard caret movement, undo and redo, and clipboard support.
- Long notes scroll in both directions: wheel scrolling plus draggable horizontal and vertical scrollbars.
- Vector annotation tools: marker, highlighter, and eraser with strokes stored in document coordinates so they scroll with the content.
- Minimize animation that scales the card into the Blackboard icon, with interruption and reduced-motion support.
- Folders and a chronological Blackboard with exact restoration of canonical notes from previews.
- Reliable autosave through SQLite with versioned migrations, debounced writes, transactional repositories, and accurate save-state reporting.
- Layered crate design: domain, services, storage, and animation contain no desktop-only APIs, leaving room for a future mobile client.

## Project Scope

### In scope

| Area | Included |
| --- | --- |
| Platform | Native desktop application for Windows, Linux (X11) and macOS |
| UI | GPUI dock, floating note windows, editor, drawing surface, board, settings |
| Data | Local SQLite persistence, migrations, autosave, crash-safe writes |
| Editing | Rich text ranges, vector strokes, highlights, clipboard, undo and redo |
| Organization | Folders, chronological grouping, exact note restoration |
| Animation | Scale-into-icon minimize and restore, expand, reduced motion, interruption |
| Integration boundary | Versioned LLM and MCP request/response types behind a permission object (architecture only) |

### Out of scope

- Signed installers. Builds are published as plain executables, an app bundle and an archive attached to a GitHub Release; there is no installer, no Authenticode certificate and no Apple notarization yet.
- Wayland window positioning. Wayland deliberately forbids applications from placing their own windows, so Linux support targets X11 sessions, including XWayland.
- Floating contextual selection toolbar; formatting is keyboard and range-API driven.
- Full visual verification of every advanced UI path in automated environments.
- A mobile client: only the reusable layering exists today.
- Cloud sync, accounts, or telemetry. Notes stay local.

## Architecture

Dependencies point strictly inward: `app -> services -> domain`, `services -> storage -> domain`, and `app -> platform / animation -> domain`. Domain types never import GPUI, Windows, or SQLite.

| Crate | Responsibility |
| --- | --- |
| `screen-notes-domain` | Canonical note models, rich-text ranges, vector annotations, geometry, lifecycle, folders, settings |
| `screen-notes-storage` | SQLite schema, migrations, transactional repositories, debounced autosave, cache invalidation |
| `screen-notes-services` | Note lifecycle use cases and a permission boundary for future integrations |
| `screen-notes-animation` | Deterministic minimize, restore, and expand state machines, interpolation, interruption, reduced motion |
| `screen-notes-platform` | Per-OS window backends (Win32, X11, Cocoa): window lookup by title, always-on-top, geometry, pointer state, clipboard |
| `screen-notes-app` | GPUI windows and views: dock, note card, editor, drawing surface, board, settings |
| `screen-notes` | Root binary: bootstrap, global state, shutdown, logging |

## Requirements

- Rust stable toolchain, edition 2021. Install with rustup.
- Windows 10 or 11, Linux with an X11 session, or macOS 11 or newer.
- Cargo, which ships with Rust. Dependencies are pinned by `Cargo.lock`.
- No external database server is required; SQLite is bundled.

Building on Linux additionally needs the X11, Wayland, font and Vulkan development packages used by GPUI:

```bash
sudo apt install build-essential pkg-config libfontconfig1-dev libfreetype-dev \
  libxkbcommon-dev libxkbcommon-x11-dev libwayland-dev libx11-xcb-dev \
  libxcb1-dev libxcb-randr0-dev libxcb-shape0-dev libxcb-xfixes0-dev \
  libvulkan-dev libegl1-mesa-dev
```

## Installation

Prebuilt builds for all three platforms are attached to a [GitHub Release](https://github.com/samm329-ui/Screen_Notes/releases/latest). Verify the download against the attached `SHA256SUMS.txt`.

| Platform | File | First launch |
| --- | --- | --- |
| Windows 10/11 (x64) | `Screen-Notes-Windows-x64.exe` | SmartScreen warns about an unknown publisher: **More info → Run anyway** |
| Linux (x64, X11) | `Screen-Notes-Linux-x64.tar.gz` | Extract and run `./Screen-Notes-Linux-x64/screen-notes` |
| macOS 11+ (universal) | `Screen-Notes-macOS-universal.zip` | Unsigned and not notarized: right-click the app → **Open** → **Open**, or `xattr -dr com.apple.quarantine "Screen Notes.app"` |

There is no installer; each file is the whole application. The Linux archive includes a desktop-entry file and a short README listing runtime libraries.

If the Windows exe appears to do nothing on first launch, read `%APPDATA%\Screen Notes\screen-notes.log`: startup failures are recorded there and shown in a dialog instead of failing silently. SmartScreen still warns about the unknown publisher — choose **More info → Run anyway**.

Build from source instead:

```bash
git clone https://github.com/samm329-ui/Screen_Notes.git
cd Screen_Notes
cargo build --release
cargo test --workspace
cargo run --release
```

For a faster development loop:

```bash
cargo build
cargo run
```

## Quick Start

1. Launch the app. A compact dock appears at the right edge of the screen.
2. Click New note to create a floating card over any application.
3. Type directly in the card. Use Ctrl+B, Ctrl+I, and Ctrl+U on Windows and Linux, or Command+B, Command+I, and Command+U on macOS, for bold, italic, and underline.
4. Select the marker or highlighter tool to draw on the card; long notes scroll with the wheel or the draggable scrollbars.
5. Minimize a card to send it to the board, then open Blackboard to browse and restore notes.
6. Use Settings to change dock corner and inset, colours, font size, autosave, stroke settings, and reduced motion.

## Configuration and Data

Notes are one local SQLite database per user, in the platform's usual application data directory:

- Windows: `%APPDATA%\Screen Notes\screen-notes.db`
- macOS: `~/Library/Application Support/Screen Notes/screen-notes.db`
- Linux: `$XDG_DATA_HOME/Screen Notes/screen-notes.db`, usually `~/.local/share/Screen Notes/screen-notes.db`

The database and schema are created automatically on first launch, with forward migrations. Window geometry, settings, folders, and note state are all persisted locally; nothing is sent anywhere. Reduced motion can be enabled in Settings for instant state transitions.

## Testing

```bash
cargo test --workspace
cargo check --workspace
```

The deterministic suite covers note identity, timestamp preservation, folder-deletion safety, rich-text ranges, Unicode offsets, vector stroke serialization, partial erasing, basket round-trips, window clamping, animation geometry, interruption, reduced motion, autosave flow, and migration idempotence.

## Documentation

- `docs/sticky-notes/ARCHITECTURE.md` - layered design and key decisions
- `docs/sticky-notes/IMPLEMENTATION_PLAN.md` - phased plan and final status
- `docs/sticky-notes/FINAL_IMPLEMENTATION_REPORT.md` - honest feature-by-feature report
- `docs/sticky-notes/` - data model, persistence, window management, animation engine, mobile portability, and LLM/MCP boundary notes
- `docs/production/` and `docs/production-qa/` - production and QA reports
- `docs/RELEASING.md` - how a tag becomes a downloadable build, and why signing matters

## Roadmap and Known Limitations

- Always-on-top, the board, and basket visuals are implemented and unit-tested, but were not fully verified in automated environments. The minimize animation and two-axis scrolling were verified by hand.
- The Linux and macOS backends are new. Both compile and pass the test suite on GitHub's runners, and the Windows build has had the most real desktop use; report anything that misbehaves.
- Linux window management needs an X11 session. Under a pure Wayland session the app runs, but the compositor refuses every move, resize and always-on-top request.
- macOS builds are unsigned and not notarized, so Gatekeeper blocks the first launch. Cards hide the native title bar and traffic lights and draw their own window controls.
- Windows DPI virtualization made some scripted header-button clicks unreliable during testing.
- A contextual selection toolbar and an installer are not yet included.
- LLM and MCP access is an architectural boundary, not an active integration.

See `docs/sticky-notes/FINAL_IMPLEMENTATION_REPORT.md` for the full status.

## Contributing

Contributions are welcome. Please keep changes within the layered architecture, add focused tests for behaviour changes, and do not mark a feature complete on compilation alone. See `CONTRIBUTING.md` for details.

## License

Distributed under the MIT License. See `LICENSE` for the full text.

## Repository Metadata

Description: A compact native sticky-notes workspace for Windows, Linux and macOS, built in Rust + GPUI, with rich text, vector drawing, folders, autosave and exact note restoration.

Topics: rust, rust-lang, gpui, sticky-notes, desktop-app, windows, linux, macos, productivity, notes, sqlite, native, text-editor, drawing, todo.
