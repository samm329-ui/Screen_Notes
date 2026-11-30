use crate::color::{Color, NotePalette};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum DockEdge {
    Right,
    Left,
}

/// Where the compact dock sits. Chosen in Settings; it is never dragged.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum DockCorner {
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
    RightCenter,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ApplicationSettings {
    pub dock_edge: DockEdge,
    pub dock_corner: DockCorner,
    pub dock_offset_px: f32,
    pub reduced_motion: bool,
    pub default_note_color: Color,
    pub autosave_debounce_ms: u64,
    pub basket_badge: bool,
    pub show_format_pill: bool,
    pub default_font_size: f32,
    pub marker_width: f32,
    pub highlighter_width: f32,
    pub stroke_opacity: f32,
}

impl Default for ApplicationSettings {
    fn default() -> Self {
        Self {
            dock_edge: DockEdge::Right,
            dock_corner: DockCorner::RightCenter,
            dock_offset_px: 12.0,
            reduced_motion: false,
            default_note_color: NotePalette::BUTTER,
            autosave_debounce_ms: 600,
            basket_badge: true,
            show_format_pill: true,
            default_font_size: 13.0,
            marker_width: 3.0,
            highlighter_width: 14.0,
            stroke_opacity: 0.6,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_are_compact_and_right_aligned() {
        let settings = ApplicationSettings::default();
        assert_eq!(settings.dock_edge, DockEdge::Right);
        assert!(settings.dock_offset_px < 32.0);
        assert!(settings.basket_badge);
    }
}
