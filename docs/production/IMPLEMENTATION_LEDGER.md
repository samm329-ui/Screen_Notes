# Implementation Ledger — Screen Notes stabilization pass

| Change | Files | Reason / evidence |
|---|---|---|
| Removed nested `state_update` from `toggle_basket/toggle_board/toggle_settings` | `screen-notes-app/src/lib.rs` | P0 GPUI double-lease panic on every dock button click |
| Replaced glyph icons with SVG asset registry | new `src/icons.rs`, `lib.rs`, `Cargo.toml` (platform HiDpi feature) | premium icon requirement; icon unit tests + `01-svg-card.png` |
| SVG elements given explicit text colour | `lib.rs` | GPUI only paints SVG when `style.text.color` is set; blank dock evidence |
| Removed global minimum window size | `lib.rs` | min width widened dock from 98 to 168 physical px |
| Native drag via global cursor tracking + DPI-correct move | `screen-notes-platform/src/lib.rs`, `lib.rs` | GPUI window-control hitboxes did not move window; verified rect change |
| Clipboard fallback via Win32 CF_UNICODETEXT | `screen-notes-platform/src/lib.rs`, `lib.rs` | paste reliability; verified `02-paste.png` |
| Genie: DPI-correct `move_window`, basket-icon target, 520 ms, non-uniform squash, no fade overlay | `screen-notes-animation/src/lib.rs`, `lib.rs` | animation read as fade; contact sheet now shows path |
| Window removal moved into the defer callback using its live `Window` | `lib.rs` | `handle.update(... remove_window)` returned `window not found`; note now removed after minimize |
| Production QA evidence tree | `docs/production/`, `docs/production-qa/` | evidence correlation requirement |

All changes are in the working tree; no Git repository exists, so there are no commits.
