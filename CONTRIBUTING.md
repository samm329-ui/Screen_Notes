# Contributing to Screen Notes

Thanks for your interest in improving Screen Notes. This document explains how to set up the project, how changes are expected to be structured, and how to get a pull request reviewed.

## Ground rules

- Keep the layered architecture intact. Dependencies point inward: `app -> services -> domain`, `services -> storage -> domain`, and `app -> platform / animation -> domain`.
- Domain types must not import GPUI, Windows, or SQLite types.
- A feature is not complete on compilation alone. Add a focused test and, where a real GUI is available, runtime evidence.
- Be honest about limitations. Do not claim visual verification that did not happen.

## Setup

```powershell
git clone https://github.com/samm329-ui/Screen_Notes.git
cd Screen_Notes
cargo build
cargo test --workspace
cargo run
```

You need a stable Rust toolchain and Windows 10 or 11, Linux with an X11 session, or macOS 11 or newer. No external database server is required. Building on Linux also needs GPUI's X11, Wayland, font and Vulkan development packages; the full command is in the README.

## Where to make changes

| Change | Location |
| --- | --- |
| Note models, rich text, geometry, lifecycle rules | `crates/screen-notes-domain` |
| SQLite schema, migrations, repositories | `crates/screen-notes-storage` |
| Use cases, permissions, save queue | `crates/screen-notes-services` |
| Animation state machines | `crates/screen-notes-animation` |
| Per-OS window and display adapters (Win32, X11, Cocoa) | `crates/screen-notes-platform` |
| GPUI windows and views | `crates/screen-notes-app` |
| Design and QA documentation | `docs/` |

## Tests

Run the full deterministic suite before opening a pull request:

```powershell
cargo test --workspace
```

Add tests for behaviour changes in the crate that owns the behaviour. Prefer pure, headless tests for domain, storage, services, and animation logic.

## Commits

Use short, descriptive commit messages and keep each commit focused on one logical change. A conventional prefix is welcome but not required:

```text
feat(editor): add range-based underline toggle
fix(storage): flush pending saves on window close
docs: clarify reduced-motion behaviour
```

## Pull requests

1. Fork the repository and create a topic branch from `main`.
2. Make your change with focused commits.
3. Run `cargo test --workspace` and `cargo check --workspace`.
4. Fill out the pull request template, including what changed, how you verified it, and any known limitations.
5. Link any related issue.

## Reporting bugs

Open an issue using the bug report template. Include the steps to reproduce, expected and actual behaviour, your OS and version (and whether Linux is running X11 or Wayland), Rust version, and any relevant log output. Include screenshots only when they add real evidence.

## Code of conduct

Participation is governed by `CODE_OF_CONDUCT.md`. Security issues should be reported privately as described in `SECURITY.md`.
