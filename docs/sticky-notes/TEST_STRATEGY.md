# Test Strategy — Screen Notes

## 1. Principles

- Deterministic, headless tests for domain, storage, services and animation; no GUI dependency.
- Every critical requirement has at least one named test.
- Test actual behaviour, not only serialization round-trips.
- Runtime and visual checks are recorded with evidence; unavailable capabilities are reported as blocked, never fabricated.

## 2. Layers

### A. Domain unit tests (`screen-notes-domain`)
Note creation and identity; deletion; folder assignment/removal; creation-timestamp preservation; rich-text serialization; stroke and highlight serialization; basket transitions; pin state; window-state restoration.

### B. Persistence tests (`screen-notes-storage`)
Create/reopen; edit/reopen; formatting change/reopen; add stroke/reopen; erase stroke/reopen; move/resize/reopen; minimize/restore; folder save; safe folder deletion; interrupted-write recovery; schema upgrade from an older version.

### C. Animation tests (`screen-notes-animation`)
Minimize start geometry; basket target correctness; completion event triggers lifecycle transition; interrupted animation preserves the note; restore uses the same note identity; reduced-motion path; display-change geometry clamping.

### D. Native window tests (`screen-notes-platform`)
Geometry and DPI conversion; monitor containment/clamping; window-to-note mapping; always-on-top application where a desktop session is available.

### E. UI integration tests (`screen-notes-app`)
Full journey: launch → create → paste → format → highlight → draw → scroll → pin → save → minimize → restore → folder → retrieve → edit → restart → exact restoration.

### F. Performance tests
Startup time; dock appearance; note creation latency; edit latency; draw latency; autosave latency; basket transition duration; restore duration; board load; memory with multiple notes. Measurements must come from actual runs.

## 3. Commands

```powershell
cargo test --workspace          # all deterministic tests
cargo test -p screen-notes-domain
cargo test -p screen-notes-storage
cargo test -p screen-notes-animation
cargo run                       # launch native app (requires desktop session)
```

## 4. Visual verification

Screenshots are captured from the running native application into `docs/sticky-notes/visual-qa/`. Each capture is paired with the state that produced it. The reference-image checklist covers dock position/width/height, icon proportions, note dimensions/typography/shadows, pin placement, spacing, basket design, save badge, board appearance, animation behaviour and overall density. Pixel equality is not used as the sole criterion because font rasterisation and display scaling vary.
