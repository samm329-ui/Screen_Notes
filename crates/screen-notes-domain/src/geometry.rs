use serde::{Deserialize, Serialize};

/// Logical-pixel rectangle in screen coordinates.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct WindowRect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl WindowRect {
    pub const fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self { x, y, width, height }
    }

    pub fn clamp_to(&self, area: WindowRect) -> Self {
        let width = self.width.min(area.width);
        let height = self.height.min(area.height);
        Self {
            x: self.x.max(area.x).min(area.x + area.width - width),
            y: self.y.max(area.y).min(area.y + area.height - height),
            width,
            height,
        }
    }

    pub fn contains(&self, x: f32, y: f32) -> bool {
        x >= self.x && x <= self.x + self.width && y >= self.y && y <= self.y + self.height
    }

    pub fn center(&self) -> (f32, f32) {
        (self.x + self.width / 2.0, self.y + self.height / 2.0)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct DisplayInfo {
    pub width: f32,
    pub height: f32,
    pub scale_factor: f32,
}

impl Default for DisplayInfo {
    fn default() -> Self {
        Self {
            width: 1920.0,
            height: 1080.0,
            scale_factor: 1.0,
        }
    }
}

impl DisplayInfo {
    pub fn bounds(&self) -> WindowRect {
        WindowRect::new(0.0, 0.0, self.width, self.height)
    }
}

/// Persisted native-window geometry for one note.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct NoteWindowState {
    pub bounds: WindowRect,
    pub monitor_id: Option<String>,
    pub scale_factor: f32,
}

impl NoteWindowState {
    pub fn new(bounds: WindowRect) -> Self {
        Self {
            bounds,
            monitor_id: None,
            scale_factor: 1.0,
        }
    }

    /// Restores safely after a display change: clamp into the current display
    /// and keep usable minimum dimensions.
    pub fn restore_for_display(&self, display: &DisplayInfo) -> WindowRect {
        let min_width = 220.0f32.min(display.width);
        let min_height = 160.0f32.min(display.height);
        let mut bounds = self.bounds;
        bounds.width = bounds.width.clamp(min_width, display.width);
        bounds.height = bounds.height.clamp(min_height, display.height);
        bounds.clamp_to(display.bounds())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum NotePresentation {
    Normal,
    Expanded,
}

/// Presentation state is independent of lifecycle and organisation.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct NotePresentationState {
    pub mode: NotePresentation,
    pub normal_bounds: WindowRect,
    pub expanded_bounds: WindowRect,
    pub scroll_offset: f32,
}

impl NotePresentationState {
    pub fn new(bounds: WindowRect) -> Self {
        Self {
            mode: NotePresentation::Normal,
            normal_bounds: bounds,
            expanded_bounds: WindowRect::new(bounds.x, bounds.y, 720.0, 560.0),
            scroll_offset: 0.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamp_keeps_window_inside_display() {
        let outside = WindowRect::new(1900.0, 1000.0, 300.0, 200.0);
        let clamped = outside.clamp_to(DisplayInfo::default().bounds());
        assert!(clamped.x + clamped.width <= 1920.0);
        assert!(clamped.y + clamped.height <= 1080.0);
    }

    #[test]
    fn restore_enforces_minimum_and_display_bounds() {
        let state = NoteWindowState::new(WindowRect::new(-500.0, -500.0, 10.0, 10.0));
        let restored = state.restore_for_display(&DisplayInfo::default());
        assert!(restored.x >= 0.0 && restored.y >= 0.0);
        assert!(restored.width >= 220.0 && restored.height >= 160.0);
        assert!(restored.x + restored.width <= 1920.0);
    }

    #[test]
    fn contains_is_inclusive_on_edges() {
        let rect = WindowRect::new(10.0, 10.0, 100.0, 100.0);
        assert!(rect.contains(10.0, 10.0));
        assert!(rect.contains(110.0, 110.0));
        assert!(!rect.contains(111.0, 50.0));
    }
}
