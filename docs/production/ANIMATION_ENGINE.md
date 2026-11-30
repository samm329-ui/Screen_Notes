# Animation Engine — Screen Notes

Implemented as a pure, testable state machine in `crates/screen-notes-animation`.

## State machine
`GenieAnimation` holds `AnimationKind` (Minimize, Restore, Expand, RestoreSize), `AnimationPhase` (Idle, Running, Completed, Cancelled), start/target/basket geometry, elapsed/duration, and a reduced-motion flag. `tick(delta_ms)` emits a `Completed` event exactly once; `cancel()` emits `Cancelled` with the same note identity.

## Geometry
- Symmetric ease-in-out for both genie phases and plain resize animations.
- Genie path: the card first squashes into a thin sliver with the edge nearest the dock anchored, then the sliver travels into the dock icon and expands back. This leans toward the destination instead of scaling about the centre.
- `deformation()` peaks at the end of the squash phase and releases as the sliver lands; `genie_shape()` reports the axis, direction and deformation of the clip applied to the window. Plain Expand/RestoreSize report 0.
- `clamp_animation_to_display` keeps all endpoints on-screen after a display change.
- Reduced motion jumps to completion immediately.

## Runtime integration
`NoteView::drive_animation` advances the state machine from wall-clock time inside `Render`, moves and resizes the real window in one DPI-aware `SetWindowPos`, clips it to a tapered dock-anchored region for the genie silhouette, and commits the minimized state only after completion using `Window::defer` to avoid re-entrant state updates. The region is cleared before the window is removed.

## Tests
10 unit tests cover start geometry, basket target, the anchored squash edge, deformation peak/release, genie direction, completion event identity, interruption preservation, reduced motion, expand interpolation and display-change clamping.
