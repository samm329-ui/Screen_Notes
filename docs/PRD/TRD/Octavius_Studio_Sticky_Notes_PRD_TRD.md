# OCTAVIUS STUDIO
## Native Sticky Notes Workspace
### Product Requirements Document (PRD) + Technical Requirements Document (TRD)

**Version:** 2.0 — Scope-aligned specification  
**Date:** 30 November 2026  
**Status:** Implementation baseline / ready for technical feasibility work  
**Desktop technology:** Rust + GPUI  
**Persistence:** SQLite + local filesystem  
**Initial platform:** Windows desktop  
**Future platform:** Native iOS and Android clients using the shared Rust core

> **Product definition:** Octavius Studio is a compact, always-available desktop sticky-notes workspace. A slim vertical dock creates and manages free-floating sticky notes that can sit above any desktop application. Notes can be pinned, minimized into a dock basket with a Genie-style animation, saved into folders, and reopened later with their exact content and visual appearance.

---

# 0. Executive Product Decision

This document supersedes the earlier document-centric research/PDF workspace specification. The confirmed product is **not a PDF reader, not a document research suite, and not a general-purpose knowledge management application**. It is a focused sticky-notes application whose primary experience lives directly on the desktop, over other applications.

The supplied reference image establishes the intended interaction: an existing application remains visible in the background; Octavius presents a narrow vertical dock at the screen edge; independent sticky-note cards float over the desktop; a note can be pinned; highlighting is drawn or applied inside the note; and a save indicator confirms persistence.

The product must retain the requested capabilities without introducing unrelated panels or product areas. The interface should remain compact even when the feature set is complete.

## 0.1 Decisions locked by this specification

| Area | Decision |
|---|---|
| Product | Desktop-wide sticky notes, not a PDF/document reader |
| Launch experience | Open directly into the desktop with the vertical dock visible; no dashboard or mandatory home screen |
| Dock | Narrow vertical dock attached to the right edge by default |
| Sticky notes | Independent floating cards, movable anywhere on the desktop and above other application windows |
| Pin | Keep an individual sticky note above normal windows using native window-level support |
| Minimize | Move the note into the dock basket; do not delete it |
| Animation | Genie-inspired collapse into the basket and inverse expansion on restore |
| Note tools | Highlighter, marker/freehand pen, eraser, and text formatting; drawing tools are restricted to the note surface |
| Content | Text, rich text, pasted content, and persisted drawing/highlight layers |
| Scrolling | Each note has its own vertical scroll area and remembers its scroll position |
| Save | Automatic persistence plus an explicit Save-to-Folder action and visible save status |
| Library | A visual noticeboard/blackboard gallery showing the actual sticky-note design, grouped chronologically and by folder |
| Restore | Selecting a saved card opens the same note with its saved appearance and content |
| Technology | Keep Rust + GPUI + SQLite; do not reintroduce Next.js, React, a WebView, or a Node.js runtime |
| Mobile | Later native iOS/Android apps reuse the Rust domain/core; desktop GPUI is not treated as the mobile UI |
| AI | Optional future API/MCP/LLM integration behind a permissioned adapter; never required for core note-taking |

## 0.2 Explicitly removed from the previous scope

The earlier PDF-specific features—PDFium rendering, document page navigation, source-text anchoring, key-findings panels, and document timelines—are not part of this product definition. The new chronological board is the saved-note library, not a research timeline. The highlight/marker tools operate **inside sticky notes only**; they do not draw over or modify the underlying browser, video, editor, or other desktop application.

---

# PART A — PRODUCT REQUIREMENTS DOCUMENT (PRD)

# 1. Product Overview

## 1.1 Product vision

Create a minimal native desktop utility that makes notes immediately available while a person works in any application. A user should be able to create a note without switching away from the current task, paste text or an optional screen/region capture into it, format or mark it, move it anywhere on the screen, pin it above other windows, and later retrieve the exact same card from a personal note board.

Octavius should feel like a lightweight layer of the desktop—not like another large application window competing for screen space.

## 1.2 Core product principles

1. **Desktop first, content first.** The dock is the launcher and control surface. The sticky note is the primary work object.
2. **No lost notes.** Changes are persisted automatically. The Save command organizes a note into a folder; it is not the only protection against data loss.
3. **Visual fidelity is data.** A note is not only its text. Its color, dimensions, layout, formatting, highlights, strokes, scroll position, and pin/placement state are part of its saved state.
4. **Minimize is not delete.** The basket is a temporary holding area for notes removed from the visible desktop.
5. **Tools stay inside the card.** Highlighter, marker, and eraser cannot paint on the underlying desktop or host application.
6. **Small surface, full capability.** Advanced actions appear contextually; the dock and note chrome remain compact.
7. **Local-first.** Note creation, editing, saving, browsing, and restoring work offline.
8. **Future integrations are opt-in.** No LLM, API, plugin, or MCP connection can read notes without an explicit permission boundary.

## 1.3 Problem statement

People often need to retain short pieces of information while browsing, coding, watching a tutorial, reviewing a design, or working in another application. Switching to a separate notes application interrupts that workflow. Conventional sticky-note utilities may also lose the visual organization of a note when it is minimized or stored, and often do not provide a coherent way to organize notes as a dated visual board.

Octavius keeps notes beside the task, makes them easy to manipulate, and preserves the complete card for later retrieval.

## 1.4 Primary users

- People who collect information while working across multiple desktop applications.
- Students and researchers who create short study notes while reading or watching material.
- Developers and designers who keep temporary and persistent reference notes visible beside their tools.
- Knowledge workers who want a fast desktop capture surface and a chronological archive.

## 1.5 Product boundary

The product is a sticky-notes utility. It is not intended to replace a word processor, project manager, document reader, whiteboard suite, or cloud collaboration product. The noticeboard exists to organize and reopen sticky notes; it is not a second full editor.

---

# 2. User Experience and Interface Specification

## 2.1 Launch experience

On application launch:

1. Start the native desktop process and restore the last valid workspace state.
2. Show the compact vertical dock at the right edge of the primary display (or the last chosen display, if still connected).
3. Restore notes that were open on the desktop during the previous session, subject to the user's last-session restore setting.
4. Keep notes that were minimized in the basket inside the basket; do not unexpectedly reopen them as full-size cards.
5. Restore pinned state, note dimensions, note positions, z-order, and scroll position where the display topology permits.
6. Do not show a dashboard, onboarding wizard, document list, or unrelated home screen during normal launch.

The first-run experience may show a short, dismissible explanation of the dock and note interactions, but it must not block note creation.

## 2.2 Desktop composition

The desktop experience contains only three primary visual elements:

- **Vertical dock:** the compact command surface attached to the right screen edge.
- **Floating sticky notes:** independent note windows positioned anywhere on the desktop.
- **Basket / saved-note board:** the temporary basket is integrated into the dock; the full saved-note board opens only when requested.

The underlying desktop and application remain visible. Octavius must not replace the current application with a large full-screen workspace.

## 2.3 Vertical dock

The dock is narrow, vertically arranged, and visually quiet. It is visible immediately after launch and remains accessible while the user works in other applications.

### Required dock controls

| Order | Control | Primary behavior |
|---|---|---|
| 1 | New Note (+) | Creates a blank sticky note near the current pointer or in a safe visible position; its compact secondary menu may also capture a screen/region into a note (P1) |
| 2 | Highlighter | Activates text or freehand highlighting inside the active sticky note only |
| 3 | Marker | Activates freehand marker/pen drawing inside the active sticky note only |
| 4 | Eraser | Erases marker/highlighter marks inside the active sticky note only |
| 5 | Text Format | Opens a compact contextual formatting strip for selected text/caret in the active note |
| 6 | Save | Saves/organizes the active note into a selected folder or its current folder; confirms saved state |
| 7 | Basket | Opens the dock-attached basket drawer and displays minimized notes and their count/fill indicator |
| 8 | Note Board / Folders | Opens the visual saved-note board and folder navigation |

The order may be visually tuned, but all actions must remain available. Tool controls that require an active note are disabled or show a brief “Create or select a note” hint when no note is active.

### Dock behavior

- Dock remains anchored to the right edge by default.
- The basket drawer opens inward, to the left of the dock, so it does not extend beyond the screen edge.
- Dock buttons have clear hover, pressed, selected, and disabled states.
- Dock width is fixed to a compact design token; labels may appear on hover or in accessibility text rather than permanently widening the dock.
- Dock does not grow into a large multi-panel sidebar.
- The dock can be moved to another display through a simple display/placement setting; this is a desktop placement setting, not a new workspace.

## 2.4 Sticky note window

Each sticky note is an independent floating card. It is not a node in a graph and does not connect to other notes through ports or node handles.

### Required card anatomy

- Compact top/header strip with pin, maximize/restore-size, and overflow/minimize actions.
- Editable title or first-line heading.
- Scrollable content region.
- Optional small visual save-state indicator.
- Resize affordance at the corners/edges, visible on hover where appropriate.
- Contextual editing controls that appear only when the note is active or text is selected.

### Required behavior

- Move the note by dragging its header or designated drag region.
- Resize it from supported edges/corners.
- Double-click the header or use the maximize/restore-size control to expand a note to its configured working size and return it to its prior size.
- Scroll long content vertically inside the note.
- Preserve note scroll independently from the desktop scroll position.
- Support click-to-focus and z-order changes when a note is selected.
- Allow multiple notes to remain open simultaneously.
- Prevent note contents from being clipped when a note is resized smaller; the body scrolls instead.
- Avoid opening new notes directly under the dock or completely off-screen.
- Keep note windows operable while other application windows are in focus, subject to OS focus rules.

## 2.5 Pinning semantics

“Pin” means **keep this individual sticky-note window above normal application windows**. It does not mean “save,” “bookmark,” or “put in a folder.”

- A pin icon is shown in the note header.
- Pinned notes use the platform's topmost-window mechanism where supported.
- Unpinning returns the note to normal window stacking.
- Pin state is persisted and restored.
- Pinning one note must not automatically pin every note or the dock.
- If the OS/window manager cannot guarantee topmost behavior, show a clear supported/unsupported state rather than silently claiming that the note is pinned.

## 2.6 Note content and formatting

The user can type or paste content into a note. The first release must support:

- Plain-text paste.
- Rich-text paste where the clipboard format is supported.
- Multiple paragraphs and line breaks.
- Bold, italic, underline, and strikethrough.
- Font family selection from available/bundled fonts.
- Font size and text color.
- Heading/emphasis styles.
- Text alignment and basic lists where feasible without expanding the UI into a word processor.
- Undo and redo for content edits and drawing operations.

When the user selects text or places the caret in a text run, a compact contextual formatting strip appears. Hover may reveal the strip or action affordance; applying bold/italic/font changes must act on the selected text or current typing position, not on an arbitrary word merely because the pointer passed over it.

## 2.7 Highlight, marker, and eraser tools

All drawing and highlighting operations are clipped to the sticky-note content surface.

### Highlighter

- Semi-transparent stroke or selected-text highlight.
- Multiple colors.
- Rounded stroke ends and subtle opacity.
- Drawn or applied only inside the active note.
- Must remain visible behind/around text as appropriate without making text unreadable.

### Marker

- Freehand stroke tool for underlines, circles, arrows, and quick emphasis.
- Adjustable color and stroke width through a small tool popover.
- Stroke coordinates are relative to the note content surface, not desktop pixels.

### Eraser

- Removes marker/highlighter strokes within the active note.
- Supports stroke-level or segment-level erasing, depending on the chosen implementation.
- Does not erase note text unless a distinct text-selection delete action is used.

### Scope protection

When a drawing tool is active, input outside the sticky-note surface must not draw on the desktop, browser, video player, or another application. If focus moves away from the active note, the tool exits drawing mode or remains visibly scoped to that note.

### Screen/region capture into a note (P1)

The compact New Note action menu may offer Capture Screen or Capture Region. The user chooses a display or rectangular region, confirms the capture, and inserts the resulting image as an attachment block into a new or active sticky note. The capture is stored locally as a note asset, can be resized within the note, and is included in the exact saved-note state. The capture flow must not silently capture protected/password fields where the platform provides a protected-content signal, must display a capture boundary before confirmation, and must never upload the image automatically.

## 2.8 Scroll behavior

- Each note has its own vertical scroll container.
- Mouse-wheel/trackpad input over the note body scrolls that note.
- Input over the note header moves/selects the note instead of scrolling its body.
- Scroll position is persisted on a debounced basis and restored when the note is reopened.
- When the pointer is outside the note, normal scrolling behavior of the underlying application is preserved.

## 2.9 Saving and save-state feedback

There are two different operations:

**Automatic persistence:** every content, style, geometry, pin, and scroll change is saved locally. This protects the user's work and does not require pressing Save.

**Save to Folder:** the explicit Save dock action assigns the note to a folder/board collection (or confirms its existing folder). This is an organization action, not the only persistence mechanism.

Required save indicators:

- Saving… while a write is pending.
- Saved when the durable transaction succeeds.
- Save failed when persistence fails, with a retry path and the in-memory note retained.
- Unsaved changes must never be falsely shown as Saved.

A small confirmation badge may appear near the dock or note, then fade without obstructing work.

## 2.10 Basket — minimized notes

The basket is a dock-integrated holding area for notes minimized to reduce screen clutter.

### Basket behavior

- Minimizing a note sends it to the basket; it does not delete it or remove its saved folder membership.
- Basket shows a count and a visual stack/fill motif made from small note previews.
- The basket drawer opens adjacent to the dock and lists/tiles the minimized notes.
- Each item preserves the full note state, even if the basket preview is small.
- Restoring an item opens the same sticky note with its previous size, content, style, drawings, scroll position, and last usable position.
- If the previous monitor is disconnected or the saved position is no longer visible, restore to a safe visible location and preserve the original placement metadata for reconciliation.
- Basket order is based on most recently minimized by default; the original note creation timestamp remains unchanged.
- Basket is not the trash. Deleting a note is a separate, explicit overflow action with confirmation/undo.

### Basket versus saved board

| Basket | Saved-note board |
|---|---|
| Temporary parking for minimized open notes | Durable visual library of notes assigned to folders |
| Accessed from the dock basket button | Accessed through the Note Board / Folders control |
| Stores minimized/open-session state | Stores folder membership and chronological organization |
| Restore returns a note to the desktop | Selecting a card opens the same note on the desktop |
| Not a deletion area | Not a separate copy of the note; references the same note identity |

## 2.11 Genie-style minimize and restore animation

The minimize animation should be inspired by the macOS Genie metaphor without copying proprietary assets. It should communicate that the full note is moving into the basket, not disappearing.

### Minimize sequence

1. User activates Minimize or the note's close-to-basket action.
2. Capture the note's current visual frame and geometry.
3. Animate the note surface toward the basket icon/drawer target.
4. Apply a smooth curved deformation/scale-down with corner convergence toward the basket target.
5. Fade the note as the animation reaches the basket.
6. Persist its minimized state and add its thumbnail to the basket.
7. Update the basket count/fill motif.

### Restore sequence

1. User selects a basket item.
2. Read the stored note geometry and full visual state.
3. Create/show the note window at the restored target position.
4. Animate from the basket target to the note's restored size and location.
5. Restore normal interaction only after the note window is ready.

### Expand / maximize animation

- The note header includes a maximize/restore-size action; double-clicking the header may invoke the same action.
- Expanding a note morphs it smoothly from its current card bounds to its configured expanded bounds while retaining the same note identity and content surface.
- Restoring from expanded size animates back to the previous user-set size and position.
- The expand/restore-size transition uses the same motion language as the Genie-inspired minimize/restore transition, but its target is the note's expanded bounds rather than the basket.
- Maximizing a note does not move it into the basket and does not change folder membership or saved state.

### Animation requirements

- Basket minimize/restore target duration: 280–450 ms, tuned by motion testing. Expand/restore-size target duration: 220–350 ms.
- Motion should feel smooth and responsive, not elastic or playful to the point of distraction.
- The card must not flicker, duplicate, or leave a ghost window.
- The basket icon is the animation target for minimize/restore; the basket drawer need not remain open.
- Expand/restore-size must preserve the note's stable identity and must not create a second editable instance.
- If the animation cannot run (reduced-motion setting, device performance, window-manager restriction), minimize/restore/expand immediately with a short fade or no animation.
- Animation must not delay persistence; state transitions must remain correct if animation is interrupted.

## 2.12 Saved-note board / noticeboard

The saved-note board is the visual library. It should resemble a clean pinning board/blackboard surface, with sticky notes displayed as visual cards—not a generic spreadsheet or text-only list.

### Required board behavior

- Accessed only when the user chooses Note Board / Folders.
- Shows user folders and an unfiled area.
- Shows each saved note as a visual miniature of the actual sticky note.
- Preserves note background, typography hierarchy, title, selected formatting, and a small preview of markers/highlights where possible.
- Groups notes by creation/work date; default order is newest date group first, with notes inside a date group ordered by creation time.
- Folder filtering must not change original creation timestamps.
- Clicking a card opens the actual note on the desktop; it does not create a copy.
- Reopened note uses the same note ID and restores its exact content and visual state.
- Long notes use a clipped preview in the board; opening the card restores the full scrollable note.
- Board thumbnails are derived previews. The canonical note document remains the source of truth.

### Folder operations

- Create folder.
- Rename folder.
- Move note into/out of folder.
- View notes in a folder.
- Delete an empty folder or move its notes to Unfiled; do not silently delete contained notes.
- Folder ordering may be user-controlled; note chronology remains creation-based unless the user explicitly changes the sort view.

The board must remain a focused library view, not a new large feature suite. Its essential purpose is to find and reopen notes.

---

# 3. Primary User Journeys

## Journey A — Launch and create a note

1. User launches Octavius Studio.
2. The vertical dock appears on the right edge; previously open notes are restored according to session settings.
3. User clicks New Note (+).
4. A blank sticky note appears near the pointer or in a safe open region.
5. The note receives focus and the caret is ready for typing.
6. User types or pastes content.
7. Automatic persistence saves changes and the note shows Saved after the storage transaction succeeds.

## Journey B — Format and mark a note

1. User selects text inside a sticky note.
2. Contextual formatting strip appears.
3. User applies bold, italic, font, size, or text color.
4. User activates Highlighter or Marker from the dock.
5. User draws/highlights inside the note surface.
6. User uses Eraser to remove a mark.
7. All content and stroke changes are saved and restored on reopen.

## Journey C — Pin a note above another application

1. User opens or creates a note.
2. User selects the pin icon.
3. The note is promoted to the platform's topmost window level.
4. User switches to a browser, editor, video player, or other application.
5. The pinned note remains visible above normal windows.
6. User unpins it when no longer needed.

## Journey D — Reduce clutter using the basket

1. The desktop becomes crowded with open notes.
2. User minimizes a note.
3. The note animates toward the dock basket using the Genie-style transition.
4. The basket count and miniature stack update.
5. The note is no longer visible as a full card, but remains fully persisted.
6. User opens the basket and selects the note.
7. The inverse animation restores it to its last valid size and position.

## Journey E — Save and retrieve an exact note

1. User clicks Save on an active note.
2. User chooses a folder or accepts its existing folder.
3. The note is represented on the saved-note board in chronological order.
4. User later opens Note Board / Folders.
5. User sees the same sticky-note design as a visual card.
6. User clicks the card.
7. The original note opens on the desktop with the same text, styling, drawing/highlight layer, dimensions, and scroll state.

## Journey F — Capture a screen region into a note (P1)

1. User opens the compact New Note action menu.
2. User chooses Capture Region.
3. A native selection overlay lets the user select a rectangle of the current desktop.
4. User confirms the selection.
5. Octavius creates a new note (or inserts into the active note) with the capture as a local image block.
6. The user can resize or remove the image inside the note; autosave preserves the attachment.

## Journey G — Verify a note with an LLM in a future release

1. User selects a note or folder and chooses Verify / Ask Assistant from an explicitly enabled integration surface.
2. Octavius shows what content will be shared and with which provider/agent.
3. User approves the request.
4. The integration adapter supplies only the permitted note content and context.
5. The assistant returns a structured verification report with evidence/source references where available.
6. The original note remains unchanged; the report is stored separately or inserted only after explicit user action.

---

# 4. Functional Requirements

Priority definitions: **P0** = required for first production desktop release; **P1** = required for a complete near-term product expansion; **P2** = future extension.

## 4.1 Application lifecycle and dock

| ID | Requirement | Priority |
|---|---|---|
| FR-001 | Launch directly to the desktop with the compact vertical dock visible | P0 |
| FR-002 | Restore prior open/minimized note states on relaunch | P0 |
| FR-003 | Display the dock at the right edge by default | P0 |
| FR-004 | Provide New Note, Highlighter, Marker, Eraser, Text Format, Save, Basket, and Note Board/Folder actions | P0 |
| FR-005 | Keep dock controls compact and expose detailed options contextually | P0 |
| FR-006 | Open the basket drawer inward from the dock | P0 |
| FR-007 | Display clear hover, pressed, selected, disabled, and save-status states | P0 |
| FR-008 | Support multiple displays and safe dock placement | P1 |

## 4.2 Sticky-note lifecycle

| ID | Requirement | Priority |
|---|---|---|
| FR-010 | Create an independent sticky-note window from the dock | P0 |
| FR-011 | Place the new note near the pointer or a safe visible location | P0 |
| FR-012 | Allow multiple notes to remain open | P0 |
| FR-013 | Drag notes across the desktop and between displays | P0 |
| FR-014 | Resize notes from corners/edges | P0 |
| FR-015 | Scroll long note content vertically and independently | P0 |
| FR-016 | Focus a note and bring it to the appropriate z-order | P0 |
| FR-017 | Pin/unpin an individual note above normal windows where supported | P0 |
| FR-018 | Minimize a note into the basket without deleting it | P0 |
| FR-019 | Restore a basket note with its full state | P0 |
| FR-020 | Delete a note only through an explicit action, separate from minimize | P0 |
| FR-021 | Persist note size, position, display, z-order, pin state, maximize/restore-size state, and scroll position | P0 |

## 4.3 Note editing and tools

| ID | Requirement | Priority |
|---|---|---|
| FR-030 | Support typing and plain-text paste | P0 |
| FR-031 | Support rich-text paste when clipboard formats are available | P0 |
| FR-032 | Support bold, italic, underline, strikethrough, font family, size, and text color | P0 |
| FR-033 | Display formatting controls contextually for selected text/current caret | P0 |
| FR-034 | Support text highlighting within the note | P0 |
| FR-035 | Support semi-transparent freehand highlighter strokes within the note | P0 |
| FR-036 | Support freehand marker/pen strokes within the note | P0 |
| FR-037 | Support an eraser for note drawing/highlighting layers | P0 |
| FR-038 | Clip all drawing input and rendering to the note content surface | P0 |
| FR-039 | Store stroke geometry relative to the note, not the desktop | P0 |
| FR-040 | Support undo/redo for text, formatting, drawing, and erasing | P0 |
| FR-041 | Preserve rich formatting and marks across save/reopen | P0 |
| FR-042 | Support image paste/embedded image content in notes | P1 |

## 4.4 Save, folders, basket, and board

| ID | Requirement | Priority |
|---|---|---|
| FR-050 | Automatically persist all note changes | P0 |
| FR-051 | Show Saving, Saved, and Save Failed states accurately | P0 |
| FR-052 | Provide an explicit Save-to-Folder action | P0 |
| FR-053 | Save the exact visual/content state of the note, not only extracted text | P0 |
| FR-054 | Show minimized notes in the dock basket with count and visual fill/stack | P0 |
| FR-055 | Distinguish basket state from folder/library state | P0 |
| FR-056 | Provide the visual saved-note board | P0 |
| FR-057 | Group board notes chronologically by creation/work date | P0 |
| FR-058 | Support folders and Unfiled | P0 |
| FR-059 | Render board cards as previews of the actual sticky notes | P0 |
| FR-060 | Open the original note identity when a board card is selected | P0 |
| FR-061 | Restore all styles, strokes, content, size, and scroll state from the board | P0 |
| FR-062 | Support folder create, rename, move, and safe deletion | P1 |
| FR-063 | Keep a stable creation timestamp independent of later edits/moves | P0 |

## 4.5 Animation and polish

| ID | Requirement | Priority |
|---|---|---|
| FR-070 | Animate note minimization toward the basket target | P0 |
| FR-071 | Animate restoration from basket to desktop position | P0 |
| FR-072 | Provide a reduced-motion/no-animation fallback | P0 |
| FR-073 | Avoid visual duplication, flicker, or ghost windows during transitions | P0 |
| FR-074 | Keep animation independent from persistence success/failure | P0 |
| FR-075 | Animate save feedback subtly without blocking the next action | P1 |
| FR-076 | Animate note expansion to configured expanded bounds and restore to the prior user-set size | P0 |
| FR-077 | Preserve content, scroll, pin, and lifecycle state during expand/restore-size transitions | P0 |
| FR-078 | Offer screen/region capture into a new or active note from the compact New Note action menu; store it locally as a note asset | P1 |

## 4.6 Future LLM, API, and MCP integration

| ID | Requirement | Priority |
|---|---|---|
| FR-080 | Keep note operations behind a stable application-service/API boundary | P0 architectural requirement |
| FR-081 | Define versioned note read/search/export interfaces for future integrations | P0 architectural requirement |
| FR-082 | Provide optional provider adapters for local or remote LLMs | P2 |
| FR-083 | Provide an optional MCP server adapter exposing approved note resources/tools | P2 |
| FR-084 | Require explicit user consent before any note content leaves the device | P0 security requirement |
| FR-085 | Support folder/note-level permission scopes | P2 |
| FR-086 | Keep verification results separate from original note content | P2 |
| FR-087 | Record provider/model, request time, selected context, and evidence references for a verification | P2 |
| FR-088 | Require confirmation for integrations that create, edit, move, or delete notes | P0 security requirement |

## 4.7 Future native mobile application

| ID | Requirement | Priority |
|---|---|---|
| FR-090 | Keep the Rust domain and serialization model independent of GPUI | P0 architectural requirement |
| FR-091 | Define a stable FFI boundary for native mobile clients | P1 |
| FR-092 | Reuse note content, style, folder, basket/archive, and board data models on mobile | P1 |
| FR-093 | Provide native iOS and Android interfaces in a later phase | P2 |
| FR-094 | Preserve note identity and visual state when transferring/importing between platforms | P1 |
| FR-095 | Do not assume mobile OSs allow unrestricted desktop-style always-on-top overlays | P0 platform constraint |

---

# 5. Non-Functional Requirements

## 5.1 Performance targets

These are initial engineering targets, not measured claims. They must be validated on agreed reference hardware.

| Metric | Initial target |
|---|---|
| Cold desktop launch | Under 2 seconds to show dock on reference hardware |
| New note creation | Under 150 ms perceived response |
| Drag interaction | 60 FPS target on reference hardware; graceful fallback on weaker devices |
| Text entry latency | Under 50 ms perceived response under normal load |
| Autosave acknowledgement | Under 500 ms for typical note edits |
| Basket transition | 280–450 ms target animation duration |
| Expand/restore-size transition | 220–350 ms target animation duration |
| Board first display | Under 1 second for a typical local library |
| Restore from basket | Under 300 ms to interactive state, excluding optional animation completion |
| Memory | Bounded by number/size of open notes and assets; avoid unbounded per-note caches |

The system must remain usable on an 8 GB RAM Windows machine. It must not start a browser runtime, local LLM, or high-memory service as a prerequisite for ordinary note-taking.

## 5.2 Reliability

- A committed edit must survive normal application restart.
- A forced shutdown must not corrupt the database or silently discard previously committed notes.
- If a save operation fails, retain the in-memory document and provide a retry/error state.
- A failed animation must not leave a note in neither the desktop nor the basket.
- Display changes and resolution changes must not strand notes permanently off-screen.

## 5.3 Privacy and offline operation

- All core operations run locally.
- No note content is uploaded by default.
- No telemetry may include note text, pasted content, or drawing content.
- No account or cloud connection is required for the desktop MVP.
- AI integration is disabled until the user configures and authorizes it.

## 5.4 Accessibility and input

- Dock controls must have accessible names and keyboard focus states.
- Notes must be navigable with keyboard where practical.
- Color cannot be the only indicator of note state.
- Reduced-motion preference must disable or simplify Genie transitions.
- Text contrast must remain readable across note themes.

---

# PART B — TECHNICAL REQUIREMENTS DOCUMENT (TRD)

# 6. Technology and Architecture Decisions

## 6.1 Technology baseline — no stack change

Retain the Rust-first native direction already selected:

| Layer | Technology | Use |
|---|---|---|
| Core language | Rust | Domain models, services, persistence, animation orchestration, integration adapters |
| Desktop UI | GPUI | Native dock, note windows, basket drawer, board, contextual controls |
| Desktop window/platform access | Small platform-specific Rust adapters | Topmost state, display geometry, native window behavior, application lifecycle |
| Database | SQLite | Durable note, folder, basket, settings, and verification metadata |
| Serialization | serde | Versioned note document and API payloads |
| Logging | tracing | Diagnostics without logging private note content |
| Error handling | thiserror / anyhow | Typed domain/platform errors |
| Mobile core bridge | UniFFI or a stable C ABI (decision at mobile phase) | Expose shared Rust core to native mobile UIs |

Do not bring back Next.js, React, a browser/WebView frontend, Node.js, Python, or Playwright as dependencies of the product runtime. Keep Cargo dependencies locked and the GPUI revision pinned. GPUI remains actively developed and its public project documentation warns that breaking changes may occur before 1.0; this must be handled through pinning and a platform feasibility gate.

## 6.2 Logical architecture

```text
OCTAVIUS STUDIO PROCESS
  GPUI desktop presentation
    - Right-edge dock window
    - Independent sticky-note windows
    - Basket drawer and saved-note board
  Rust application core
    - Note, content, folder, basket, board, and save services
    - Versioned domain model and commands
    - SQLite metadata/state plus local note assets
    - Native platform adapter (windowing, topmost, displays)
  Future extension boundary
    - Versioned note API | MCP adapter | LLM provider adapters
```

## 6.3 Core architectural rules

1. GPUI views do not contain database queries or domain business rules.
2. All note mutations pass through application services.
3. The domain model is independent of GPUI and desktop operating-system APIs.
4. Desktop-specific window management is isolated behind a platform adapter.
5. A note's visual state is stored as structured data, not as a screenshot alone.
6. Snapshots/thumbnails are derived assets; the structured note model is authoritative.
7. The integration layer cannot bypass user permissions or call repositories directly.
8. Mobile clients reuse the Rust core and data contracts; they do not reuse desktop window behavior as-is.

---

# 7. Desktop Window and Overlay Architecture

## 7.1 Window composition

Use a persistent dock window plus independently managed sticky-note windows (or an equivalent native window-host abstraction that provides the same independent behavior).

**Dock window**
- Narrow, right-edge anchored.
- Persistent during normal work.
- Owns New Note, tools, Save, Basket, and Board controls.
- Basket drawer opens inward from this window.

**Sticky-note windows**
- One native top-level window per visible note, or an equivalent platform-native surface with independent geometry and z-order.
- No standard application chrome; use the custom sticky-note frame.
- Movable and resizable independently.
- Can be promoted to topmost state individually.
- Content is rendered by the note UI component.

**Board window/view**
- Opened only on request.
- Displays saved note previews in a board-like arrangement.
- Does not replace the desktop dock or force all notes into one large canvas.

The exact GPUI window API and operating-system bridging required for transparent, borderless, topmost windows and native screen-region capture must be confirmed in Milestone 0 or the capture phase. Do not assume that GPUI alone provides every required OS-level behavior.

## 7.2 Platform window adapter

Define a trait boundary conceptually similar to:

```rust
trait DesktopWindowHost {
    fn create_note_window(&self, note_id: NoteId, bounds: Rect) -> Result<WindowHandle>;
    fn set_always_on_top(&self, window: WindowHandle, enabled: bool) -> Result<()>;
    fn capture_region(&self, display_id: DisplayId, bounds: Rect) -> Result<CapturedImage>;
    fn set_bounds(&self, window: WindowHandle, bounds: Rect) -> Result<()>;
    fn get_display_layout(&self) -> Result<Vec<DisplayInfo>>;
    fn bring_to_front(&self, window: WindowHandle) -> Result<()>;
    fn close_or_hide(&self, window: WindowHandle) -> Result<()>;
}
```

This is a conceptual contract; signatures may change after the GPUI spike. Windows should be the first fully validated platform. macOS/Linux implementations can be added behind the same boundary. Window-manager restrictions—particularly on Linux Wayland and mobile systems—must be reported honestly instead of faked.

## 7.3 Display and coordinate model

Persist desktop placement in logical desktop coordinates with display identity and scale metadata:

- display identifier when available;
- display bounds;
- scale factor/DPI;
- note x/y;
- note width/height;
- z-order or restore order;
- last active display;
- last visible bounds.

On launch, validate saved geometry against currently connected displays. If a display is missing or the note is fully off-screen, move the window to the nearest safe visible area while retaining enough metadata to avoid losing the prior layout.

The note's drawing and text geometry must use note-local coordinates. Desktop coordinates are used only for window placement.

## 7.4 Input isolation

- Note windows accept pointer/keyboard input only within their bounds.
- The dock handles its own input region.
- Drawing tools must clip to the note's content rectangle.
- No global transparent overlay may intercept clicks intended for the underlying application.
- Clicking/scrolling outside an Octavius window must continue to work normally in the host application.
- Dragging the note header and editing text must be distinct hit-test zones.

---

# 8. Note Rendering and Document Model

## 8.1 Canonical note representation

A note must be stored as a versioned structured document. Do not store only flattened text or a rendered screenshot.

Recommended conceptual model:

```text
StickyNote
  id: NoteId
  title: optional string
  content: NoteDocument
  appearance: NoteAppearance
  geometry: DesktopGeometry
  behavior: NoteBehavior
  organization: NoteOrganization
  lifecycle: NoteLifecycle
  timestamps: NoteTimestamps
  schema_version: integer
```

### NoteDocument

- ordered blocks: paragraph, heading, list, image/attachment (phase-dependent);
- text runs with formatting marks;
- inline text highlights;
- drawing layers and stroke records;
- embedded asset references;
- document-level content revision.

### NoteAppearance

- background color/theme;
- text color defaults;
- font family defaults;
- default font size;
- note border/corner treatment;
- optional texture/style token;
- card padding and spacing tokens.

### DesktopGeometry

- x/y/width/height;
- display identifier;
- scale factor at save time;
- z-order/restore order;
- last known safe bounds;
- expanded bounds and pre-expanded bounds for maximize/restore-size.

### NoteBehavior

- pinned/always-on-top state;
- minimized-to-basket state;
- expanded/maximized-size state;
- scroll offset;
- last focused block/selection where safe;
- last visible/open state.

### NoteOrganization

- folder ID or Unfiled;
- creation sequence;
- created date/time;
- last edited date/time;
- optional tags only if included in a later phase.

## 8.2 Rich-text representation

Use a versioned block/run document model. Example:

```json
{
  "schema_version": 1,
  "blocks": [
    {
      "type": "paragraph",
      "runs": [
        {"text": "Important point", "marks": ["bold"]},
        {"text": " — explanation", "marks": ["italic"]}
      ]
    }
  ]
}
```

The production schema must also represent font family, size, color, underline/strikethrough, text highlight, list structure, and attachment references. It must be versioned and migrated explicitly when changed.

## 8.3 Drawing representation

Store each stroke as note-local data:

- stroke ID;
- tool type (highlighter or marker);
- color/alpha;
- width;
- point sequence in normalized note-content coordinates;
- creation order;
- optional pressure data if supported by input hardware;
- deleted/erased state or edited stroke geometry.

The eraser must update the canonical drawing model. It must not merely paint the note background over a mark, because note backgrounds and styles may change.

## 8.4 Exact visual restoration

The saved note must restore:

- title and all text;
- block/run formatting;
- note background and appearance settings;
- font selections and sizes;
- highlights and marker strokes;
- stroke ordering/layers;
- note width and height;
- scroll position;
- folder membership;
- pinned state where platform policy permits;
- last desktop position where the monitor remains available.

A small thumbnail is not an acceptable substitute for the canonical note. Thumbnails are for board/basket previews only.

If a stored font is unavailable on another platform, use the declared fallback chain and preserve the original font family metadata so the note can render correctly when that font becomes available.

---

# 9. Basket and Genie Animation Engine

## 9.1 State machine

A note should have explicit lifecycle states:

```text
CREATED -> OPEN -> MINIMIZING -> IN_BASKET -> RESTORING -> OPEN
                    |                             |
                    +---------> DELETING <--------+

OPEN <-> EXPANDING <-> EXPANDED <-> RESTORING_SIZE <-> OPEN
```

Expand/restore-size states are transient presentation states layered over the note lifecycle. They must not alter whether the note is saved, filed, pinned, or in the basket.

Saved-to-folder is an orthogonal organization state, not a replacement lifecycle state. A note can be saved to a folder and also be minimized in the basket.

## 9.2 Minimize command flow

1. Validate that the note is open and not already transitioning.
2. Read its latest geometry and content revision.
3. Persist a transition intent/state so interruption can be recovered.
4. Render/capture a temporary visual surface for animation.
5. Animate to the basket target using the Genie-inspired deformation.
6. Hide/destroy the visible note window after the animation reaches the target.
7. Mark the note `IN_BASKET` and persist minimized timestamp/order.
8. Update basket count and preview.

If the process crashes during animation, startup reconciliation must use the persisted transition intent and canonical note state to decide whether the note should be restored in the basket or on the desktop. It must never be lost.

## 9.3 Restore command flow

1. Load the canonical note record and all content/style/drawing data.
2. Resolve its prior display and bounds.
3. Create the note window in a non-interactive preparation state.
4. Animate from the basket anchor to the resolved note bounds.
5. Make the window interactive and focus it.
6. Clear basket lifecycle state and persist the new open state.

## 9.4 Expand/restore-size command flow

1. Read and persist the current user-set bounds as `pre_expanded_bounds`.
2. Resolve configured expanded bounds within the visible work area, respecting the dock and safe margins.
3. Prepare a transition surface from the current note frame.
4. Animate the same note identity to expanded bounds.
5. Update the native note window bounds and mark the note expanded after the target surface is ready.
6. On restore-size, animate back to `pre_expanded_bounds`, then clear the expanded-size state.
7. Keep note text, drawings, scroll offset, folder membership, basket membership, and pin state unchanged.

If the note is in the basket, expanding it must first follow the basket restore flow; the two transitions must not execute concurrently.

## 9.5 Animation implementation options

The implementation may use a GPU-rendered intermediate surface or a platform window snapshot/overlay. The selected method must be validated for GPUI and target OS. The animation must never depend on destroying the canonical note view before a recoverable state is committed.

---

# 10. Application Services and Persistence

## 10.1 Service boundaries

Recommended application services:

- `NoteService`: create, read, update, duplicate, delete, minimize, restore, pin, resize, move.
- `NoteContentService`: text insertion, formatting, paste, highlight, marker, eraser, undo/redo.
- `FolderService`: create, rename, assign, move, list, remove safely.
- `BasketService`: list, count, order, minimize/restore coordination.
- `BoardService`: date grouping, folder filtering, preview generation, open-note action.
- `SaveService`: autosave scheduling, explicit folder save, save-state reporting, retry.
- `DesktopWindowService`: note/dock window lifecycle and monitor geometry.
- `ScreenCaptureService` (P1): native display/region capture, user confirmation, and local asset insertion.
- `IntegrationService`: future API/MCP/LLM request mediation and permission checks.

## 10.2 Database schema — initial logical tables

### `notes`

- `id` (stable UUID/ULID primary key)
- `schema_version`
- `title`
- `content_json`
- `appearance_json`
- `geometry_json`
- `behavior_json`
- `lifecycle_state`
- `folder_id` nullable
- `created_at`
- `updated_at`
- `content_revision`
- `deleted_at` nullable

### `folders`

- `id`
- `name`
- `sort_order`
- `created_at`
- `updated_at`

### `basket_entries`

- `note_id` unique foreign key
- `minimized_at`
- `basket_order`
- `transition_state` nullable/recoverable

### `note_assets`

- `id`
- `note_id`
- `asset_type`
- `relative_path` or blob reference
- `content_hash`
- `created_at`

### `note_previews`

- `note_id`
- `preview_path`
- `content_revision`
- `generated_at`

### `note_history` (optional if implemented for undo persistence)

- `id`
- `note_id`
- `revision`
- `operation_type`
- `payload_json`
- `created_at`

### `integration_permissions` (future phase)

- `id`
- `integration_id`
- `scope_type` (note/folder/read-only/write)
- `scope_id`
- `permissions_json`
- `granted_at`
- `revoked_at`

### `verification_records` (future phase)

- `id`
- `note_id`
- `note_revision`
- `provider_id`
- `model_id`
- `request_summary`
- `result_json`
- `evidence_json`
- `created_at`

Use foreign keys, uniqueness constraints, database migrations, and transactions for related state changes.

## 10.3 Autosave behavior

- Text input can be debounced briefly to avoid a write for every keystroke, but the user must not risk losing a long editing session.
- Geometry changes are saved after drag/resize completion and at safe checkpoints during long interactions.
- Stroke operations are committed after stroke completion; large strokes may be chunked safely.
- Scroll position is saved with a debounce.
- Pin, minimize, restore, folder, and delete operations use immediate transactions.
- Save-state changes to Saved only after commit success.
- A failed write leaves the in-memory edit intact and marks the note as Save Failed.

Enable SQLite WAL mode if validated for the selected storage access pattern. Ensure database checkpointing and backup behavior are tested. Use a single controlled write path or serialized write queue to avoid conflicting concurrent writers.

## 10.4 Undo and redo

Undo/redo must cover at least:

- text insertion/deletion;
- formatting changes;
- highlight addition/removal;
- marker stroke addition/removal;
- eraser operations;
- note background/style changes;
- note movement/resizing where practical.

Undo state must be scoped per note. Switching between notes must not apply one note's undo command to another note.

## 10.5 Local storage layout

Use OS-appropriate application data directories. Do not hardcode a developer machine path.

```text
OctaviusStudio/
  database/
    workspace.sqlite
  notes/
    <note-id>/
      assets/
      preview.png
  cache/
    board-previews/
  backups/
  logs/
```

The folder structure is an implementation detail; database records and stable note IDs remain authoritative.

---

# 11. Saved-Note Board and Preview Rendering

## 11.1 Board rendering

The board must render a visual representation of each note using the same note renderer or a deterministic preview renderer. Do not hand-build a visually unrelated thumbnail style.

The preview should preserve the card's principal appearance: background, header/title, font hierarchy, visible rich-text marks, and sample drawing/highlight marks.

## 11.2 Chronological grouping

- Use immutable `created_at` for the original creation date.
- Display date groups in descending date order by default (newest working date first).
- Within a date group, display notes in creation sequence.
- Editing a note does not move it to a new creation date group.
- If a “last edited” view is later added, it must be a separate sort mode rather than changing creation chronology.

## 11.3 Open-from-board behavior

Selecting a board card:

1. Resolves the stable note ID.
2. Loads canonical note data.
3. If the note is already open, focuses the existing window rather than opening a duplicate.
4. If minimized, restores it from the basket.
5. If closed, opens it at the last valid desktop position or a safe visible location.
6. Preserves its exact content/appearance; the board preview is not edited in place.

---

# 12. Future API, Plugin, LLM, and MCP Architecture

## 12.1 Architectural objective

Prepare the application so an LLM or an external agent can later inspect selected notes, verify claims, retrieve additional information, or produce a structured review without coupling the note editor to a particular model provider.

The AI path must be an adapter, not the core product. Notes work when every AI integration is disconnected.

## 12.2 Integration layers

```text
Octavius Note UI
  -> Integration consent surface
  -> IntegrationService (permission gate)
  -> Versioned Note API / read model
  -> Note and Folder Services
  -> Optional adapters: local/remote LLM or external MCP host
```

## 12.3 API boundary

All future external access must use a versioned application-service interface. Suggested read operations:

- `list_notes(scope)`
- `get_note(note_id, revision?)`
- `search_notes(query, scope)`
- `list_folders()`
- `get_folder(folder_id)`
- `get_note_preview(note_id)`

Suggested future action operations:

- `request_note_verification(note_id, revision, question)`
- `create_verification_report(note_id, report)`
- `propose_note_update(note_id, patch)`

A proposal must not directly overwrite the original note. User confirmation is required before applying a proposed modification.

## 12.4 MCP adapter

In a later phase, provide an optional MCP server adapter. MCP supports exposing tools and resources to an LLM-connected host; its tool guidance recommends clear visibility of exposed tools and human control over tool invocation. The current specification also defines transport choices including local stdio and Streamable HTTP. Use a local stdio transport as the default desktop integration path where practical; if HTTP is added, bind locally, authenticate appropriately, and never expose a LAN listener by default.

Initial MCP resource concepts:

- selected note content and metadata;
- user-approved folder contents;
- note revision/history summary;
- note preview metadata.

Initial read-only tool concepts:

- search approved notes;
- retrieve a note;
- compare two approved notes;
- request a verification report.

Write tools, when eventually provided, must be separately permissioned and require user confirmation for each consequential mutation.

## 12.5 Verification record

An LLM verification result must be separate from the original note. It should record:

- note ID and exact note revision inspected;
- question/task submitted;
- provider and model identifier;
- timestamp;
- evidence or cited sources returned;
- result classification (supported, contradicted, or insufficient evidence);
- explanation and limitations;
- user decision (accepted, rejected, or not reviewed).

The system must not display a model-generated answer as a verified fact without indicating that it is an AI-assisted assessment and retaining its evidence trail.

## 12.6 Consent and security

- AI features are opt-in and disabled by default.
- Before sending content externally, show the exact note/folder scope and provider destination.
- Allow per-note and per-folder consent scopes.
- Never send all notes by default.
- Do not expose filesystem access or unrestricted database access to an LLM tool.
- Store provider secrets in OS credential storage, not in plaintext configuration or note records.
- Log integration metadata and tool actions without logging full private note content by default.
- Revoke access immediately when a permission is removed.
- Require user confirmation for note edits, movement, deletion, or folder changes initiated by external agents.

---

# 13. Future Native Mobile Architecture

## 13.1 Reuse strategy

The desktop implementation should keep these layers reusable:

- note domain models;
- rich-content schema;
- drawing/highlight model;
- folder and chronology logic;
- persistence repositories where the target platform allows;
- serialization and migration logic;
- validation and service commands;
- API/MCP integration contracts.

GPUI remains the desktop UI framework. The future mobile application should use native mobile presentation layers while calling the shared Rust core through a stable FFI boundary (UniFFI or a C ABI, selected during the mobile feasibility phase).

## 13.2 Mobile UX mapping

- Desktop vertical dock maps to a compact mobile creation/tool bar.
- Desktop floating note windows map to native in-app note cards/editors.
- Basket maps to a minimized/shelved notes area.
- Saved-note board maps to a touch-friendly chronological folder board.
- Pinning maps to an in-app pinned/favorite state; system-wide always-on-top behavior must not be assumed on iOS/Android.
- Marker/highlighter/eraser controls should support touch and stylus input.

## 13.3 Data compatibility

A note created on desktop must be readable by the future mobile client without lossy conversion. All schemas must be versioned. Desktop-specific geometry must be stored separately from content so mobile can adapt the note to a narrow viewport without rewriting its canonical content.

Cross-device synchronization is not required for the first desktop release. The data model should leave a stable path for a later encrypted sync service or controlled project export/import, but no cloud service is mandatory now.

---

# 14. Rust Workspace Structure

Recommended workspace structure:

```text
octavius-sticky-notes/
  Cargo.toml
  Cargo.lock
  apps/
    desktop/
      src/
        main.rs
        app.rs
        dock_window.rs
        note_window.rs
        board_window.rs
        startup.rs
  crates/
    domain/
      note.rs
      content.rs
      appearance.rs
      geometry.rs
      folder.rs
      lifecycle.rs
    application/
      note_service.rs
      content_service.rs
      folder_service.rs
      basket_service.rs
      board_service.rs
      save_service.rs
    ui-gpui/
      dock/
      sticky_note/
      basket/
      board/
      context_toolbar/
      animation/
    desktop-platform/
      windows/
      macos/
      linux/
      display_layout.rs
      window_host.rs
    storage/
      database.rs
      migrations/
      repositories/
      assets.rs
    integration-api/
      contract/
      permissions/
      adapters/
      mcp-server/       # future phase
      llm-providers/    # future phase
    mobile-bridge/      # future phase
  resources/
    fonts/
    icons/
  tests/
    unit/
    integration/
    persistence/
    windowing/
    animation/
    performance/
  docs/
    PRD.md
    TRD.md
    DATA_MODEL.md
    API_CONTRACT.md
```

The exact crate split can be refined, but domain and application services must not depend on GPUI. Avoid creating excessive tiny crates before boundaries are proven; the structure is a dependency map, not a requirement to create an empty crate for every folder immediately.

---

# 15. Testing and Acceptance Requirements

## 15.1 Unit tests

Test:

- note model serialization/deserialization;
- schema migrations;
- rich-text mark application;
- stroke coordinate normalization;
- eraser geometry;
- note-local clipping bounds;
- folder assignment;
- chronological grouping;
- basket ordering;
- lifecycle state transitions;
- display geometry reconciliation;
- save-state transitions;
- integration permission checks.

## 15.2 Integration tests

Test:

- create note from dock;
- paste text and rich text;
- format selected text;
- highlight and draw inside the note;
- erase strokes;
- scroll long note;
- move and resize note;
- pin and unpin note above another application;
- minimize into basket;
- restore from basket;
- save to folder;
- open from board;
- restart and restore exact visual state;
- open same note twice without duplicate windows;
- delete with confirmation and undo/recovery where supported.

## 15.3 Windowing tests

On Windows, verify:

- dock stays at the right edge;
- note windows can be moved across monitors;
- pinned notes remain above normal windows;
- unpinned notes obey normal z-order;
- clicking through empty desktop regions still reaches the underlying application;
- drawing input does not leak outside note bounds;
- display removal/resolution changes recover notes to safe bounds;
- minimize/restore does not leave ghost or duplicate windows.

Equivalent platform tests are required before claiming support on macOS/Linux.

## 15.4 Persistence and fidelity tests

Create a reference note containing:

- multiple paragraphs;
- mixed bold/italic/underline runs;
- multiple font sizes;
- text and freehand highlights;
- marker strokes;
- a long scrollable body;
- a custom note background;
- a non-default width/height;
- pin state and folder membership.

Save, close, restart, and reopen it. Compare the restored structured model and rendered output against the saved reference. The test must verify content and style properties, not only screenshot similarity.

## 15.5 Performance tests

Measure:

- time to show dock;
- note creation latency;
- expand/restore-size frame pacing;
- text input latency;
- drag/resize frame time;
- stroke render frame time;
- autosave duration;
- basket animation frame time;
- board preview generation/display time;
- memory use with 1, 5, 10, and 25 open notes;
- memory use with many minimized/saved notes.

The application must use bounded caches and must not keep every note window's full rendering resources alive when minimized.

---

# 16. Development Phases and Release Gates

## Phase 0 — Native desktop feasibility spike

Prove the risky OS/UI capabilities before building the complete product:

1. Standalone Rust + GPUI application launches on Windows.
2. Compact right-edge dock appears.
3. Create a separate borderless sticky-note window.
4. Move and resize it over another application.
5. Toggle always-on-top for that note only.
6. Confirm pointer input outside the note still reaches the host application.
7. Draw/highlight inside the note and prove drawing is clipped to the note.
8. Show a prototype basket target and animate a note into/out of it.
9. Persist a sample note in SQLite and restore it after restart.

**Exit gate:** all nine capabilities work in one native executable on the target Windows setup. A successful compile alone is not sufficient.

## Phase 1 — Desktop note core

- application startup and dock;
- independent note windows;
- create, edit, move, resize, scroll;
- basic rich text and paste;
- automatic persistence;
- pin/unpin;
- save state indicator.

## Phase 2 — Drawing, basket, and animation

- highlighter, marker, eraser;
- note-local drawing layers;
- undo/redo;
- basket data model and UI;
- Genie-inspired minimize/restore transitions;
- crash-safe lifecycle reconciliation.

## Phase 3 — Folders and visual board

- Save-to-Folder;
- folder management;
- noticeboard/blackboard gallery;
- chronological date grouping;
- note previews;
- restore exact note by stable ID.

## Phase 4 — Desktop hardening and release

- multi-monitor handling;
- accessibility and reduced-motion behavior;
- performance optimization;
- backup/migration validation;
- installer and bundled dependencies;
- complete regression tests.

## Phase 5 — Integration foundation

- stable versioned note API contracts;
- permission model;
- optional MCP server adapter;
- LLM provider adapters;
- verification record UI/data model;
- user confirmation and audit trail.

This phase may be implemented after the stable note core; it must not delay the offline note-taking MVP.

## Phase 6 — Native mobile clients

- compile shared Rust core for mobile targets;
- select FFI mechanism;
- build native iOS and Android interfaces;
- adapt board, basket, and note editor to touch/stylus;
- add optional encrypted sync only after a separate product/security decision.

---

# 17. Definition of Done

A feature is complete only when all applicable conditions are satisfied:

1. It has a defined Rust domain/API contract.
2. The visible control performs a real operation.
3. The operation passes through an application service.
4. Persistent state is saved when required.
5. Error states are visible and recoverable.
6. Undo/redo behavior is implemented where applicable.
7. Unit tests cover the domain behavior.
8. Integration tests cover the user journey.
9. Visual behavior is checked at normal Windows display scaling and at least one alternate scaling.
10. Restart tests prove state restoration.

A static dock, decorative sticky-note mockup, hard-coded basket count, fake Genie animation, or screenshot-only board is not an implementation.

---

# 18. Risks and Mandatory Engineering Checks

| Risk | Why it matters | Required mitigation / gate |
|---|---|---|
| GPUI pre-1.0 API changes | Framework changes can break builds | Pin exact revision; isolate UI framework; update intentionally |
| Native topmost windows | Not guaranteed by a cross-platform UI framework alone | Prove per-note always-on-top in Phase 0 through platform adapter |
| Input capture leakage | Overlay must not block the app beneath it | Test hit regions and pointer routing before full UI |
| Multi-monitor geometry | Notes can reopen off-screen | Persist display metadata and implement safe-bound reconciliation |
| Genie transition | Native window hide/show can cause flicker | Use transition surface/overlay and crash-safe lifecycle state |
| Exact visual restoration | Flattened text cannot reconstruct a designed card | Versioned rich-content + style + drawing model; previews are derived only |
| Font mismatch | Fonts can differ across systems | Preserve font metadata and fallback chain; bundle only fonts with appropriate rights |
| Large note content/assets | Can increase memory and storage | Lazy-load assets, use bounded caches, stream large blobs |
| Database write contention | UI edits and animations can race | Central write queue/transaction policy; revision checks |
| Mobile OS differences | Desktop always-on-top behavior does not map directly | Reuse core; implement native in-app note experience on mobile |
| LLM data exposure | Notes may contain private information | Opt-in scopes, exact payload preview, provider isolation, revocation, audit |

---

# 19. Final Product Acceptance Checklist

The first production desktop release is accepted only when:

- [ ] Launch opens the desktop dock directly; no unnecessary home screen appears.
- [ ] The compact vertical dock is visible on the right edge.
- [ ] New Note creates a floating card over the current desktop context.
- [ ] Multiple sticky notes can coexist and be moved anywhere within supported desktop bounds.
- [ ] Individual pinning keeps a note above normal windows on the supported platform.
- [ ] Highlighter, marker, and eraser operate only inside a sticky note.
- [ ] Text formatting applies to selected text/current caret and includes bold, italic, and font controls.
- [ ] Long notes scroll independently and restore their scroll position.
- [ ] Automatic persistence works without pressing Save.
- [ ] Save assigns/retains folder membership and produces accurate save feedback.
- [ ] Minimizing a note sends it to the basket; it is not deleted.
- [ ] Basket visibly reflects minimized notes and supports restore.
- [ ] Genie-inspired minimize and restore animations work, with reduced-motion fallback.
- [ ] Expanding/maximizing and restoring a note uses the same polished motion language and preserves the prior size.
- [ ] The New Note action menu can capture a screen/region into a local image block in a note (P1).
- [ ] The saved-note board shows visual previews of the original sticky notes.
- [ ] Notes are grouped chronologically by creation date and can be organized in folders.
- [ ] Selecting a board card opens the same note identity with exact content and visual state.
- [ ] Restart restores open notes, basket state, folder organization, and note appearance.
- [ ] No mandatory internet, AI, Node.js, WebView, or cloud service is required.
- [ ] Rust domain/services are independent of GPUI so a native mobile client can reuse them later.
- [ ] Future API/MCP/LLM integration is permissioned and cannot silently overwrite notes.

---

# 20. Implementation Contract — What Must Not Drift

The implementation team must preserve these non-negotiable requirements:

1. **Product simplicity:** dock + sticky notes + basket + visual note board. Do not add unrelated dashboards, research panels, task managers, or document-reader features.
2. **Full feature set:** compact UX does not mean removing the requested functions. Pinning, scroll, formatting, highlighting, marker, eraser, save, folders, basket, exact restoration, expand/restore-size motion, and Genie-style basket motion remain in scope.
3. **Note-only drawing:** highlighter/marker/eraser tools never act on the underlying screen or another application.
4. **Exact note persistence:** preserve structured content and visual state, not just text or an image.
5. **Minimize is reversible:** basket is a holding area, not deletion.
6. **Stable note identity:** the board opens the original note, never an approximate duplicate.
7. **Native implementation:** Rust + GPUI desktop, SQLite local storage, no browser-based frontend.
8. **Future portability:** shared Rust core, separate native mobile presentation.
9. **AI boundary:** optional API/MCP/LLM layer, user-controlled and auditable.
10. **Proof over mockups:** each release gate requires working interactions, persistence tests, and visual verification.

**Final objective:** Launch Octavius Studio, see a compact vertical dock, create a sticky note over any desktop application, write or paste content, format and mark it, pin it, minimize it into the basket with a Genie-style animation, save it into a folder, and later open the same card from a chronological visual board exactly as it was created. The same Rust core must remain reusable for future native mobile clients and optional, permissioned LLM/API/MCP integrations.

---

# References and Technical Notes

1. GPUI public project documentation: https://github.com/zed-industries/zed/tree/main/crates/gpui — current project guidance describes GPUI as an actively developed Rust UI framework and warns that pre-1.0 breaking changes may occur. Pin a known-good revision and validate required desktop window behavior before committing to the full implementation.
2. Model Context Protocol architecture: https://modelcontextprotocol.io/docs/learn/architecture — the protocol separates data and transport layers and defines tools/resources/prompts for integrations.
3. MCP 2026-07-28 server tools specification: https://modelcontextprotocol.io/specification/2026-07-28/server/tools — tool integrations should make exposed tools visible and retain human control over consequential actions.
4. MCP 2026-07-28 transports: https://modelcontextprotocol.io/specification/2026-07-28/basic/transports — use a local transport for local desktop integrations where practical; remote HTTP requires a separate security/authentication decision.

These references inform implementation boundaries; they do not replace the Phase 0 feasibility tests. Platform-specific topmost windows, transparent/borderless behavior, pointer isolation, and the Genie animation must be proven in the target build.
