# Animation Engine — Screen Notes

Implemented as a pure, testable state machine in `crates/screen-notes-animation`.

## State machine
`GenieAnimation` holds `AnimationKind` (Minimize, Restore, Expand, RestoreSize), `AnimationPhase` (Idle, Running, Completed, Cancelled), start/target/basket geometry, elapsed/duration, and a reduced-motion flag. `tick(delta_ms)` emits a `Completed` event exactly once; `cancel()` emits `Cancelled` with the same note identity.

## Geometry
- Ease-out cubic progress (`1 - (1-t)^3`).
- Genie path: the card centre interpolates from note to basket; width collapses with `t²` while height collapses with `t^0.6`, producing the asymmetric "surface drawn into the icon" deformation.
- `deformation()` reports 0..1 for visual treatment; plain Expand/RestoreSize report 0.
- `clamp_animation_to_display` keeps all endpoints on-screen after a display change.
- Reduced motion jumps to completion immediately.

## Runtime integration
`NoteView::drive_animation` advances the state machine from wall-clock time inside `Render`, resizes the real window with `Window::resize`, moves it via the platform adapter, and commits the minimized state only after completion using `Window::defer` to avoid re-entrant state updates.

## Tests
7 unit tests cover start geometry, basket target, completion event identity, interruption preservation, reduced motion, expand interpolation and display-change clamping.
