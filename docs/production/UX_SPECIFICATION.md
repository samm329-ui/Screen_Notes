# UX Specification — Screen Notes

Product surfaces: (A) right-edge vertical dock, (B) independent floating sticky notes, (C) basket + blackboard/folder library. No other dashboards or productivity modules.

## Visual tokens (current implementation)
Pastel cards: butter `#FDEC8B`, lilac `#E8DDF7`, mint `#D7EFD9`, sky `#D6EAF7`, rose `#F9D9E6`; ink `#25292E`. Card body padding 16 px, line height 1.6, bold 16 px title, hidden OS title bar with three traffic-light dots and SVG icon controls. Dark floating format pill inside each card.

## Interaction rules delivered
- One click on a dock control produces exactly one action; no control is inert.
- Note header drag tracks the pointer directly and persists final bounds.
- Pin toggles real Win32 topmost state, not just an icon.
- Minimize animates the note toward the basket icon, commits basket lifecycle only after animation completion, and removes the window.
- Restore reopens the canonical note with its original ID, geometry and content.
- Text formatting uses range-based rich-text patches; highlight is a `TextStyle` field, annotation strokes are separate vector data.
- Autosave badge reads `Saved` only after queueing/commit path succeeds.

## Interaction rules not yet delivered (see defect ledger)
Contextual selection toolbar following the selection; right-click editing and note menus; dock hover expansion with labels and reveal animation; reverse Genie restore; duplicate/export/move-to-folder actions from the note header.

## Icon language
Single Lucide-style outline SVG registry (`src/icons.rs`): 24×24 viewBox, stroke 2, round caps/joins, fill none, tones dark/muted/light/accent/purple. No emoji or mixed icon families.
