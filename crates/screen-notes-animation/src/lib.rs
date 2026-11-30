//! Pure animation state machines. No GPUI or Windows types live here, so
//! transitions and geometry can be tested deterministically without a GUI.

use screen_notes_domain::{DisplayInfo, NoteId, NoteWindowState, WindowRect};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnimationKind {
    /// Note collapses toward the basket icon.
    Minimize,
    /// Note expands from the basket to its restored desktop position.
    Restore,
    /// Note grows to its configured expanded size.
    Expand,
    /// Note returns to its pre-expansion size.
    RestoreSize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AnimationPhase {
    Idle,
    Running,
    Completed,
    Cancelled,
}

#[derive(Clone, Debug, PartialEq)]
pub enum AnimationEvent {
    Started { note_id: NoteId },
    Completed { note_id: NoteId, kind: AnimationKind },
    Cancelled { note_id: NoteId },
}

/// Deterministic interpolation state. `elapsed_ms` advances only through
/// `tick`, which makes frame-by-frame tests possible.
#[derive(Clone, Debug, PartialEq)]
pub struct GenieAnimation {
    pub note_id: NoteId,
    pub kind: AnimationKind,
    pub phase: AnimationPhase,
    pub from: WindowRect,
    pub to: WindowRect,
    pub basket: WindowRect,
    pub duration_ms: u32,
    pub elapsed_ms: u32,
    pub reduced_motion: bool,
}

impl GenieAnimation {
    pub const MINIMIZE_MS: u32 = 320;
    pub const RESTORE_MS: u32 = 320;
    pub const EXPAND_MS: u32 = 280;

    pub fn new(
        note_id: NoteId,
        kind: AnimationKind,
        from: WindowRect,
        to: WindowRect,
        basket: WindowRect,
        reduced_motion: bool,
    ) -> Self {
        let duration_ms = match kind {
            AnimationKind::Minimize => Self::MINIMIZE_MS,
            AnimationKind::Restore => Self::RESTORE_MS,
            AnimationKind::Expand | AnimationKind::RestoreSize => Self::EXPAND_MS,
        };
        let reduced_motion = reduced_motion || duration_ms == 0;
        Self {
            note_id,
            kind,
            phase: AnimationPhase::Idle,
            from,
            to,
            basket,
            duration_ms,
            elapsed_ms: 0,
            reduced_motion,
        }
    }

    pub fn start(&mut self) -> AnimationEvent {
        self.phase = if self.reduced_motion {
            self.elapsed_ms = self.duration_ms;
            AnimationPhase::Completed
        } else {
            AnimationPhase::Running
        };
        AnimationEvent::Started { note_id: self.note_id }
    }

    /// Advances the animation. Returns an event only when a boundary is
    /// crossed, so callers cannot miss the lifecycle transition.
    pub fn tick(&mut self, delta_ms: u32) -> Option<AnimationEvent> {
        if self.phase != AnimationPhase::Running {
            return None;
        }
        self.elapsed_ms = self.elapsed_ms.saturating_add(delta_ms);
        if self.elapsed_ms >= self.duration_ms {
            self.elapsed_ms = self.duration_ms;
            self.phase = AnimationPhase::Completed;
            return Some(AnimationEvent::Completed {
                note_id: self.note_id,
                kind: self.kind,
            });
        }
        None
    }

    /// An interrupted animation never destroys the note; it reports the
    /// same identity so the caller can restore persistent geometry.
    pub fn cancel(&mut self) -> AnimationEvent {
        self.phase = AnimationPhase::Cancelled;
        AnimationEvent::Cancelled { note_id: self.note_id }
    }

    pub fn progress(&self) -> f32 {
        if self.duration_ms == 0 {
            return 1.0;
        }
        (self.elapsed_ms as f32 / self.duration_ms as f32).clamp(0.0, 1.0)
    }

    /// Ease-out curve; faster at the start, gentle at the target.
    pub fn eased_progress(&self) -> f32 {
        1.0 - (1.0 - self.progress()).powi(3)
    }

    /// Geometry of the animating window for the current frame.
    pub fn current_geometry(&self) -> WindowRect {
        let t = self.eased_progress();
        match self.kind {
            AnimationKind::Minimize | AnimationKind::Restore => {
                genie_geometry(self.from, self.to, self.basket, t, self.kind)
            }
            AnimationKind::Expand | AnimationKind::RestoreSize => {
                interpolate(self.from, self.to, t)
            }
        }
    }

    /// How strongly the card is deformed into the basket (0 = card, 1 = icon).
    pub fn deformation(&self) -> f32 {
        match self.kind {
            AnimationKind::Minimize | AnimationKind::Restore => self.eased_progress(),
            _ => 0.0,
        }
    }

    pub fn is_finished(&self) -> bool {
        matches!(self.phase, AnimationPhase::Completed | AnimationPhase::Cancelled)
    }
}

fn interpolate(from: WindowRect, to: WindowRect, t: f32) -> WindowRect {
    WindowRect::new(
        from.x + (to.x - from.x) * t,
        from.y + (to.y - from.y) * t,
        from.width + (to.width - from.width) * t,
        from.height + (to.height - from.height) * t,
    )
}

/// Genie-style path: the card first leans toward the basket, then collapses
/// its long axis into the icon while converging on the target centre.
fn genie_geometry(
    from: WindowRect,
    to: WindowRect,
    basket: WindowRect,
    t: f32,
    kind: AnimationKind,
) -> WindowRect {
    let (start, end) = match kind {
        AnimationKind::Minimize => (from, basket),
        _ => (basket, to),
    };
    let (sx, sy) = start.center();
    let (ex, ey) = end.center();
    let target_width = end.width.max(8.0);
    let target_height = end.height.max(8.0);
    // Non-linear squash: the card narrows quickly into a tall sliver, then
    // the sliver is drawn down into the basket icon. This is the characteristic
    // Genie silhouette rather than a uniform fade or scale.
    let width_t = t.powf(0.45).clamp(0.0, 1.0);
    let height_t = t.powf(1.8).clamp(0.0, 1.0);
    let width = start.width + (target_width - start.width) * width_t;
    let height = start.height + (target_height - start.height) * height_t;
    let cx = sx + (ex - sx) * t;
    let cy = sy + (ey - sy) * t;
    WindowRect::new(cx - width / 2.0, cy - height / 2.0, width, height)
}

/// Recomputes animation endpoints after a display change so no frame can
/// land outside the visible monitor.
pub fn clamp_animation_to_display(animation: &mut GenieAnimation, display: &DisplayInfo) {
    let bounds = display.bounds();
    animation.from = animation.from.clamp_to(bounds);
    animation.to = animation.to.clamp_to(bounds);
    animation.basket = animation.basket.clamp_to(bounds);
}

pub fn persistent_bounds_after(animation: &GenieAnimation) -> Option<WindowRect> {
    match animation.kind {
        AnimationKind::Expand => Some(animation.to),
        AnimationKind::RestoreSize => Some(animation.to),
        AnimationKind::Restore => Some(animation.to),
        AnimationKind::Minimize => None,
    }
}

pub fn window_state_after(animation: &GenieAnimation) -> Option<NoteWindowState> {
    persistent_bounds_after(animation).map(NoteWindowState::new)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn note_id() -> NoteId {
        NoteId::new()
    }

    fn rects() -> (WindowRect, WindowRect, WindowRect) {
        (
            WindowRect::new(100.0, 100.0, 300.0, 240.0),
            WindowRect::new(420.0, 180.0, 720.0, 560.0),
            WindowRect::new(1480.0, 400.0, 48.0, 48.0),
        )
    }

    #[test]
    fn minimize_starts_from_note_and_targets_basket() {
        let (from, _, basket) = rects();
        let mut animation = GenieAnimation::new(note_id(), AnimationKind::Minimize, from, from, basket, false);
        animation.start();
        assert_eq!(animation.current_geometry(), from);
        let mut done = None;
        for _ in 0..40 {
            done = animation.tick(20);
            if done.is_some() { break; }
        }
        assert!(matches!(done, Some(AnimationEvent::Completed { kind: AnimationKind::Minimize, .. })));
        let end = animation.current_geometry();
        assert!((end.center().0 - basket.center().0).abs() < 0.01);
        assert!((end.center().1 - basket.center().1).abs() < 0.01);
        assert!(end.width < from.width);
    }

    #[test]
    fn completion_event_carries_note_identity() {
        let (from, _, basket) = rects();
        let id = note_id();
        let mut animation = GenieAnimation::new(id, AnimationKind::Minimize, from, from, basket, false);
        animation.start();
        assert_eq!(animation.tick(1000), Some(AnimationEvent::Completed { note_id: id, kind: AnimationKind::Minimize }));
        assert_eq!(animation.phase, AnimationPhase::Completed);
    }

    #[test]
    fn interruption_preserves_note_identity() {
        let (from, _, basket) = rects();
        let id = note_id();
        let mut animation = GenieAnimation::new(id, AnimationKind::Restore, basket, from, basket, false);
        animation.start();
        animation.tick(50);
        assert_eq!(animation.cancel(), AnimationEvent::Cancelled { note_id: id });
        assert_eq!(animation.phase, AnimationPhase::Cancelled);
        assert!(animation.is_finished());
        assert_eq!(animation.note_id, id);
    }

    #[test]
    fn reduced_motion_completes_immediately() {
        let (from, _, basket) = rects();
        let mut animation = GenieAnimation::new(note_id(), AnimationKind::Minimize, from, from, basket, true);
        animation.start();
        assert_eq!(animation.phase, AnimationPhase::Completed);
        assert_eq!(animation.progress(), 1.0);
        assert!(animation.tick(1000).is_none());
    }

    #[test]
    fn expand_interpolates_and_persists_target() {
        let (from, to, basket) = rects();
        let mut animation = GenieAnimation::new(note_id(), AnimationKind::Expand, from, to, basket, false);
        animation.start();
        animation.tick(GenieAnimation::EXPAND_MS / 2);
        let mid = animation.current_geometry();
        assert!(mid.width > from.width && mid.width < to.width);
        animation.tick(GenieAnimation::EXPAND_MS);
        assert_eq!(animation.current_geometry(), to);
        assert_eq!(persistent_bounds_after(&animation), Some(to));
    }

    #[test]
    fn display_change_clamps_animation_endpoints() {
        let (from, _, basket) = rects();
        let mut animation = GenieAnimation::new(
            note_id(), AnimationKind::Minimize,
            WindowRect::new(1900.0, 1000.0, 300.0, 240.0), from, basket, false,
        );
        clamp_animation_to_display(&mut animation, &DisplayInfo::default());
        assert!(animation.from.x + animation.from.width <= 1920.0);
        assert!(animation.from.y + animation.from.height <= 1080.0);
    }

    #[test]
    fn deformation_is_zero_for_plain_resize() {
        let (from, to, basket) = rects();
        let mut animation = GenieAnimation::new(note_id(), AnimationKind::Expand, from, to, basket, false);
        animation.start();
        animation.tick(100);
        assert_eq!(animation.deformation(), 0.0);
    }
}
