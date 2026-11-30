use crate::color::Color;
use crate::geometry::WindowRect;
use crate::ids::StrokeId;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Point {
    pub x: f32,
    pub y: f32,
}

impl Point {
    pub const fn new(x: f32, y: f32) -> Self {
        Self { x, y }
    }

    pub fn distance_to(self, other: Self) -> f32 {
        let dx = self.x - other.x;
        let dy = self.y - other.y;
        (dx * dx + dy * dy).sqrt()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum StrokeTool {
    Marker,
    Highlighter,
}

/// Vector stroke stored in document coordinates. Screen pixels are never
/// stored, so scrolling and display scaling cannot corrupt annotations.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DrawingStroke {
    pub id: StrokeId,
    pub tool: StrokeTool,
    pub color: Color,
    pub width: f32,
    pub opacity: f32,
    pub points: Vec<Point>,
    pub layer: u32,
    pub content_region: WindowRect,
}

impl DrawingStroke {
    pub fn new(tool: StrokeTool, color: Color, width: f32, opacity: f32, layer: u32) -> Self {
        Self {
            id: StrokeId::new(),
            tool,
            color,
            width,
            opacity,
            points: Vec::new(),
            layer,
            content_region: WindowRect::new(0.0, 0.0, 0.0, 0.0),
        }
    }

    pub fn push(&mut self, point: Point) {
        self.points.push(point);
    }

    /// Partial erasing: removes points within `radius` and returns the
    /// surviving segments as new strokes. `None` means nothing was erased.
    pub fn erase(&self, at: Point, radius: f32) -> Option<Vec<Self>> {
        let mut erased_any = false;
        let mut segments: Vec<Vec<Point>> = Vec::new();
        let mut current: Vec<Point> = Vec::new();

        for point in &self.points {
            if point.distance_to(at) <= radius {
                erased_any = true;
                if current.len() >= 2 {
                    segments.push(std::mem::take(&mut current));
                } else {
                    current.clear();
                }
            } else {
                current.push(*point);
            }
        }
        if current.len() >= 2 {
            segments.push(current);
        }
        if !erased_any {
            return None;
        }

        let mut result = Vec::new();
        for (index, points) in segments.into_iter().enumerate() {
            let mut stroke = self.clone();
            stroke.id = if index == 0 { self.id } else { StrokeId::new() };
            stroke.points = points;
            result.push(stroke);
        }
        Some(result)
    }

    /// Clamps every point into the note content rectangle so nothing can be
    /// drawn outside the card.
    pub fn clipped_to(&self, bounds: WindowRect) -> Self {
        let mut clipped = self.clone();
        clipped.points = clipped
            .points
            .into_iter()
            .map(|point| Point::new(
                point.x.clamp(bounds.x, bounds.x + bounds.width),
                point.y.clamp(bounds.y, bounds.y + bounds.height),
            ))
            .collect();
        clipped.content_region = bounds;
        clipped
    }
}

/// A rectangular text highlight, distinct from freehand marker strokes.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HighlightRegion {
    pub id: StrokeId,
    pub color: Color,
    pub opacity: f32,
    pub rect: WindowRect,
    pub layer: u32,
}

impl HighlightRegion {
    pub fn new(color: Color, opacity: f32, rect: WindowRect, layer: u32) -> Self {
        Self {
            id: StrokeId::new(),
            color,
            opacity,
            rect,
            layer,
        }
    }

    pub fn contains(&self, point: Point) -> bool {
        self.rect.contains(point.x, point.y)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_stroke() -> DrawingStroke {
        let mut stroke = DrawingStroke::new(StrokeTool::Marker, Color::new(255, 0, 0, 255), 3.0, 1.0, 0);
        for x in 0..10 {
            stroke.push(Point::new(x as f32, 0.0));
        }
        stroke
    }

    #[test]
    fn partial_erase_splits_stroke() {
        let stroke = sample_stroke();
        let segments = stroke.erase(Point::new(5.0, 0.0), 0.6).expect("stroke was erased");
        assert_eq!(segments.len(), 2);
        assert_eq!(segments[0].id, stroke.id);
        assert_ne!(segments[1].id, stroke.id);
        assert!(segments.iter().all(|s| s.points.iter().all(|p| (p.x - 5.0).abs() > 0.6)));
    }

    #[test]
    fn erase_outside_has_no_effect() {
        assert!(sample_stroke().erase(Point::new(100.0, 100.0), 1.0).is_none());
    }

    #[test]
    fn clipping_keeps_points_inside_content() {
        let stroke = sample_stroke();
        let bounds = WindowRect::new(0.0, -1.0, 5.0, 5.0);
        let clipped = stroke.clipped_to(bounds);
        assert!(clipped.points.iter().all(|p| p.x <= 5.0 && p.y >= -1.0));
        assert_eq!(clipped.content_region, bounds);
    }

    #[test]
    fn stroke_serialization_preserves_vector_data() {
        let stroke = sample_stroke();
        let json = serde_json::to_string(&stroke).expect("serialize");
        let back: DrawingStroke = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(stroke, back);
    }

    #[test]
    fn highlight_hit_test() {
        let region = HighlightRegion::new(Color::new(255, 255, 0, 120), 0.5, WindowRect::new(0.0, 0.0, 10.0, 5.0), 0);
        assert!(region.contains(Point::new(2.0, 2.0)));
        assert!(!region.contains(Point::new(20.0, 2.0)));
    }
}
