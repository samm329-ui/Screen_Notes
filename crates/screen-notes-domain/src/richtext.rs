use crate::color::Color;
use serde::{Deserialize, Serialize};
use std::ops::Range;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TextAlignment {
    Left,
    Center,
    Right,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum HeadingLevel {
    H1,
    H2,
    H3,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ListKind {
    Bullet,
    Numbered,
}

/// Style attached to a single run of text. Mixed formatting inside one note
/// is represented by consecutive runs with different styles.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TextStyle {
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub strikethrough: bool,
    pub font_family: String,
    pub font_size: f32,
    pub color: Color,
    pub alignment: TextAlignment,
    pub heading: Option<HeadingLevel>,
    pub list: Option<ListKind>,
    pub paragraph_spacing: f32,
    /// Optional marker background behind this run, used for text highlights.
    #[serde(default)]
    pub highlight: Option<Color>,
}

impl Default for TextStyle {
    fn default() -> Self {
        Self {
            bold: false,
            italic: false,
            underline: false,
            strikethrough: false,
            font_family: "Segoe UI".to_string(),
            font_size: 13.0,
            color: Color::new(0x25, 0x29, 0x2E, 0xFF),
            alignment: TextAlignment::Left,
            heading: None,
            list: None,
            paragraph_spacing: 4.0,
            highlight: None,
        }
    }
}

/// A partial style change applied only to a selected character range.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct TextStylePatch {
    pub bold: Option<bool>,
    pub italic: Option<bool>,
    pub underline: Option<bool>,
    pub strikethrough: Option<bool>,
    pub font_family: Option<String>,
    pub font_size: Option<f32>,
    pub color: Option<Color>,
    pub alignment: Option<TextAlignment>,
    pub heading: Option<Option<HeadingLevel>>,
    pub list: Option<Option<ListKind>>,
    pub paragraph_spacing: Option<f32>,
    #[serde(default)]
    pub highlight: Option<Option<Color>>,
}

impl TextStylePatch {
    pub fn apply_to(&self, style: &mut TextStyle) {
        if let Some(value) = self.bold {
            style.bold = value;
        }
        if let Some(value) = self.italic {
            style.italic = value;
        }
        if let Some(value) = self.underline {
            style.underline = value;
        }
        if let Some(value) = self.strikethrough {
            style.strikethrough = value;
        }
        if let Some(value) = &self.font_family {
            style.font_family = value.clone();
        }
        if let Some(value) = self.font_size {
            style.font_size = value;
        }
        if let Some(value) = self.color {
            style.color = value;
        }
        if let Some(value) = self.alignment {
            style.alignment = value;
        }
        if let Some(value) = self.heading {
            style.heading = value;
        }
        if let Some(value) = self.list {
            style.list = value;
        }
        if let Some(value) = self.paragraph_spacing {
            style.paragraph_spacing = value;
        }
        if let Some(value) = self.highlight {
            style.highlight = value;
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TextRun {
    pub text: String,
    pub style: TextStyle,
}

impl TextRun {
    pub fn new(text: impl Into<String>, style: TextStyle) -> Self {
        Self {
            text: text.into(),
            style,
        }
    }

    fn len(&self) -> usize {
        self.text.chars().count()
    }
}

/// Canonical rich text for a note. Offsets are character-based, not bytes,
/// so they remain stable across Unicode content and display scaling.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RichTextDocument {
    pub runs: Vec<TextRun>,
}

impl RichTextDocument {
    pub fn from_plain_text(text: &str) -> Self {
        Self {
            runs: vec![TextRun::new(text, TextStyle::default())],
        }
    }

    pub fn plain_text(&self) -> String {
        self.runs.iter().map(|run| run.text.as_str()).collect()
    }

    pub fn len(&self) -> usize {
        self.runs.iter().map(TextRun::len).sum()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Splits the document into two at a character offset.
    pub fn split_at(&self, offset: usize) -> (Self, Self) {
        let mut left = Self::default();
        let mut right = Self::default();
        let mut cursor = 0usize;
        for run in &self.runs {
            let end = cursor + run.len();
            if offset <= cursor {
                right.runs.push(run.clone());
            } else if offset >= end {
                left.runs.push(run.clone());
            } else {
                let local = offset - cursor;
                let chars: Vec<char> = run.text.chars().collect();
                let before: String = chars[..local].iter().collect();
                let after: String = chars[local..].iter().collect();
                if !before.is_empty() {
                    left.runs.push(TextRun::new(before, run.style.clone()));
                }
                if !after.is_empty() {
                    right.runs.push(TextRun::new(after, run.style.clone()));
                }
            }
            cursor = end;
        }
        (left, right)
    }

    fn append_run(&mut self, run: TextRun) {
        if !run.text.is_empty() {
            self.runs.push(run);
        }
    }

    pub fn insert_text(&mut self, offset: usize, text: &str, style: TextStyle) {
        let (mut left, right) = self.split_at(offset);
        left.append_run(TextRun::new(text, style));
        for run in right.runs {
            left.append_run(run);
        }
        left.coalesce();
        *self = left;
    }

    pub fn remove_range(&mut self, range: Range<usize>) {
        if range.start >= range.end {
            return;
        }
        let (left, right) = self.split_at(range.start);
        let (_, right) = right.split_at(range.end - range.start);
        let mut merged = Self::default();
        for run in left.runs.into_iter().chain(right.runs) {
            merged.append_run(run);
        }
        merged.coalesce();
        *self = merged;
    }

    /// Applies a style patch only to the selected character range.
    pub fn apply_style(&mut self, range: Range<usize>, patch: &TextStylePatch) {
        if range.start >= range.end {
            return;
        }
        let mut result = Self::default();
        let mut cursor = 0usize;
        for run in &self.runs {
            let start = cursor;
            let end = cursor + run.len();
            cursor = end;
            let overlap_start = range.start.max(start);
            let overlap_end = range.end.min(end);
            if overlap_start >= overlap_end {
                result.runs.push(run.clone());
                continue;
            }
            let local_start = overlap_start - start;
            let local_end = overlap_end - start;
            let chars: Vec<char> = run.text.chars().collect();
            let before: String = chars[..local_start].iter().collect();
            let middle: String = chars[local_start..local_end].iter().collect();
            let after: String = chars[local_end..].iter().collect();
            if !before.is_empty() {
                result.runs.push(TextRun::new(before, run.style.clone()));
            }
            if !middle.is_empty() {
                let mut style = run.style.clone();
                patch.apply_to(&mut style);
                result.runs.push(TextRun::new(middle, style));
            }
            if !after.is_empty() {
                result.runs.push(TextRun::new(after, run.style.clone()));
            }
        }
        result.coalesce();
        *self = result;
    }

    fn coalesce(&mut self) {
        let mut runs: Vec<TextRun> = Vec::new();
        for run in self.runs.drain(..) {
            if run.text.is_empty() {
                continue;
            }
            if let Some(last) = runs.last_mut() {
                if last.style == run.style {
                    last.text.push_str(&run.text);
                    continue;
                }
            }
            runs.push(run);
        }
        self.runs = runs;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn doc() -> RichTextDocument {
        RichTextDocument::from_plain_text("abcdef")
    }

    #[test]
    fn plain_text_round_trips() {
        let document = doc();
        assert_eq!(document.plain_text(), "abcdef");
        assert_eq!(document.len(), 6);
    }

    #[test]
    fn style_applies_only_to_selected_range() {
        let mut document = doc();
        document.apply_style(
            2..4,
            &TextStylePatch {
                bold: Some(true),
                ..Default::default()
            },
        );
        assert_eq!(document.plain_text(), "abcdef");
        assert_eq!(document.runs.len(), 3);
        assert!(!document.runs[0].style.bold);
        assert!(document.runs[1].style.bold);
        assert_eq!(document.runs[1].text, "cd");
        assert!(!document.runs[2].style.bold);
    }

    #[test]
    fn style_spanning_runs_is_merged() {
        let mut document = doc();
        document.apply_style(1..3, &TextStylePatch { italic: Some(true), ..Default::default() });
        document.apply_style(2..5, &TextStylePatch { italic: Some(true), ..Default::default() });
        assert_eq!(document.plain_text(), "abcdef");
        assert!(document.runs.iter().filter(|r| r.style.italic).all(|r| r.text.chars().all(|c| "bcde".contains(c))));
    }

    #[test]
    fn insert_and_remove_preserve_text() {
        let mut document = doc();
        document.insert_text(3, "XY", TextStyle::default());
        assert_eq!(document.plain_text(), "abcXYdef");
        document.remove_range(3..5);
        assert_eq!(document.plain_text(), "abcdef");
    }

    #[test]
    fn unicode_offsets_are_character_based() {
        let mut document = RichTextDocument::from_plain_text("aéb");
        document.apply_style(1..2, &TextStylePatch { bold: Some(true), ..Default::default() });
        assert_eq!(document.plain_text(), "aéb");
        assert_eq!(document.runs.iter().find(|r| r.style.bold).unwrap().text, "é");
    }

    #[test]
    fn serialization_keeps_mixed_formatting() {
        let mut document = doc();
        document.apply_style(1..2, &TextStylePatch { bold: Some(true), ..Default::default() });
        let json = serde_json::to_string(&document).expect("serialize");
        let back: RichTextDocument = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(document, back);
    }

    #[test]
    fn text_highlight_applies_and_clears() {
        let mut document = doc();
        let highlight = Color::new(0xFF, 0xE1, 0x66, 0xFF);
        document.apply_style(
            1..3,
            &TextStylePatch {
                highlight: Some(Some(highlight)),
                ..Default::default()
            },
        );
        assert_eq!(document.runs[1].text, "bc");
        assert_eq!(document.runs[1].style.highlight, Some(highlight));
        document.apply_style(
            1..3,
            &TextStylePatch {
                highlight: Some(None),
                ..Default::default()
            },
        );
        assert!(document.runs.iter().all(|run| run.style.highlight.is_none()));
    }
}
