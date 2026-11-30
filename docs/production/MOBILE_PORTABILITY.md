# Mobile Portability — Screen Notes

Reusable layers: `screen-notes-domain`, `screen-notes-services`, `screen-notes-storage`, `screen-notes-animation`. These contain no GPUI or Win32 types.

## Boundary
- `screen-notes-platform` owns all desktop-specific capabilities (native window handles, always-on-top, window movement, display metrics). A mobile client supplies a different implementation of these functions.
- `screen-notes-app` is the desktop GPUI presentation layer. A mobile client would provide its own UI against the same services.
- Desktop pinning (`SetWindowPos(HWND_TOPMOST)`) is explicitly a desktop capability and is never assumed by the core. Mobile pinning must use supported OS behavior.

## Data compatibility
Both clients open the same SQLite file/schema and Serde models, so notes, formatting, strokes, folders and metadata remain compatible.

## Not in this phase
No mobile UI is implemented. No mobile build target is configured. This document defines the integration boundary only.
