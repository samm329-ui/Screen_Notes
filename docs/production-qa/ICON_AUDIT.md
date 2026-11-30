# Icon Audit — Screen Notes

Single icon language: Lucide-style outline SVGs, 24×24 viewBox, stroke width 2 (target 1.75–1.9 after optical review), round caps and joins, fill none. No emoji or Unicode glyph substitutes.

Registry: `crates/screen-notes-app/src/icons.rs`
- Dock: plus, type, highlighter, scan, folder, grid, basket, settings.
- Note header: pin, expand, minus, close.
- Format pill: bold, italic, underline, text-highlight, marker, highlighter, eraser.
- Tones: dark, muted, light, accent, purple.

`AssetSource::load("icons/{name}/{tone}")` generates the SVG at runtime; `gpui::svg()` renders it as vectors at 15–20 px.

Automated checks (`cargo test -p screen-notes-app`):
- every registered icon produces a valid `<svg>` document containing vector geometry;
- tones produce distinct stroke colours.

## Outstanding visual checks (not yet claimed)
- Rendered contact sheet at 100%, 125%, 150%, 200% Windows scaling.
- Pin active vs inactive contrast in actual card header.
- Icon alignment inside 24/44 px hit areas.
- Consistency between dock, header, format pill, basket and board surfaces.
