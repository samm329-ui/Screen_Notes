# Changelog

All notable changes to this project are documented in this file.

The format is based on Keep a Changelog, and this project adheres to Semantic Versioning.

## [Unreleased]

### Added

- Initial public release of the Screen Notes workspace.
- Cargo workspace with domain, storage, services, animation, platform, and app crates.
- Native Windows GPUI dock, floating note windows, editor, drawing tools, board, folders, and settings.
- SQLite persistence with versioned migrations, debounced autosave, and exact note restoration.
- Deterministic Genie and expand animation state machines with reduced-motion handling.
- Project documentation, architecture notes, and QA reports.
- MIT license and GitHub community health files.

## [0.2.1] - 2026-12-15

### Fixed

- Windows builds now statically link the MSVC CRT, so the single exe no longer needs the VC++ Redistributable (`VCRUNTIME140.dll`) on a clean Windows install.
- Windows startup failures are now shown in a dialog and recorded in `screen-notes.log` instead of exiting silently when the exe is double-clicked (issue #2).

## [0.1.0] - 2026-11-30

### Added

- First working native build with 55 passing deterministic tests.
- Runtime verification of launch, note creation, editing, drawing, save status, and restart restoration.
