# Animation Audit — Screen Notes

## State machine (pure, tested)
`crates/screen-notes-animation/src/lib.rs` — `GenieAnimation` with kinds Minimize, Restore, Expand, RestoreSize; phases Idle/Running/Completed/Cancelled; Started/Completed/Cancelled events carrying note identity; ease-out cubic progress; reduced motion completes immediately; endpoints clamped to display bounds.

## Corrections in this pass
- Minimize/Restore duration: 380 ms → 520 ms (later than the 320–450 ms target; tune after frame capture).
- Genie squash: width collapses with `t^0.45`, height with `t^1.8` — the card narrows into a sliver before being drawn into the icon, instead of uniform scaling/fade.
- Removed dark overlay that made the transition read as a fade.
- Destination changed from the whole dock column to a 28×28 region around the Basket button.
- Win32 movement now converts GPUI logical coordinates to physical pixels with `GetDpiForWindow`, so the trajectory actually converges on the dock at scaled DPI.
- Window minimum size lowered to 120×80 so the tail of the animation can shrink.

## Evidence needed before acceptance
- 60 fps recording of minimize and restore; extract start, early, mid, approach and completion frames.
- Confirm no jump/flicker/black frame and correct basket target.
- Verify reverse animation restores the same note ID and geometry.
- Confirm reduced-motion path skips frames but still commits lifecycle state.

No animation frames have been captured since these corrections; visual acceptance is **not** claimed yet.
