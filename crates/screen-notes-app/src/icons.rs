//! Premium vector icon set for Screen Notes.
//!
//! Icons are real SVG paths (Lucide-style, 24x24, round caps) generated at
//! runtime by a small GPUI `AssetSource`. No bitmap or glyph-font fallback is
//! used, so they stay crisp at every DPI.

use anyhow::Result;
use gpui::{AssetSource, SharedString};
use std::borrow::Cow;

const DARK: &str = "#25292E";
const MUTED: &str = "#8A84A0";
const LIGHT: &str = "#FFFFFF";
const ACCENT: &str = "#FFC947";
const PURPLE: &str = "#6E56CF";

/// (name, SVG body). Stroke colour is injected by the asset source.
const ICONS: &[(&str, &str)] = &[
    (
        "plus",
        "<path d=\"M12 5v14\"/><path d=\"M5 12h14\"/>",
    ),
    (
        "type",
        "<path d=\"M4 7V4h16v3\"/><path d=\"M9 20h6\"/><path d=\"M12 4v16\"/>",
    ),
    (
        "highlighter",
        "<path d=\"m9 11-6 6v3h9l3-3\"/><path d=\"m22 12-4.6 4.6a2 2 0 0 1-2.8 0L8.4 16.4\"/><path d=\"m12 20 2-2\"/>",
    ),
    (
        "scan",
        "<path d=\"M3 7V5a2 2 0 0 1 2-2h2\"/><path d=\"M17 3h2a2 2 0 0 1 2 2v2\"/><path d=\"M21 17v2a2 2 0 0 1-2 2h-2\"/><path d=\"M7 21H5a2 2 0 0 1-2-2v-2\"/><circle cx=\"12\" cy=\"12\" r=\"3\"/>",
    ),
    (
        "folder",
        "<path d=\"M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z\"/>",
    ),
    (
        "grid",
        "<rect x=\"3\" y=\"3\" width=\"7\" height=\"7\" rx=\"1\"/><rect x=\"14\" y=\"3\" width=\"7\" height=\"7\" rx=\"1\"/><rect x=\"3\" y=\"14\" width=\"7\" height=\"7\" rx=\"1\"/><rect x=\"14\" y=\"14\" width=\"7\" height=\"7\" rx=\"1\"/>",
    ),
    (
        "basket",
        "<path d=\"m5 11 2 9h10l2-9\"/><path d=\"M3 11h18\"/><path d=\"m9 11 2-6\"/><path d=\"m15 11-2-6\"/><path d=\"M9 20v-5\"/><path d=\"M15 20v-5\"/>",
    ),
    (
        "settings",
        "<path d=\"M12.22 2h-.44a2 2 0 0 0-2 2v.18a2 2 0 0 1-1 1.73l-.43.25a2 2 0 0 1-2 0l-.15-.08a2 2 0 0 0-2.73.73l-.22.38a2 2 0 0 0 .73 2.73l.15.1a2 2 0 0 1 1 1.72v.51a2 2 0 0 1-1 1.74l-.15.09a2 2 0 0 0-.73 2.73l.22.38a2 2 0 0 0 2.73.73l.15-.08a2 2 0 0 1 2 0l.43.25a2 2 0 0 1 1 1.73V20a2 2 0 0 0 2 2h.44a2 2 0 0 0 2-2v-.18a2 2 0 0 1 1-1.73l.43-.25a2 2 0 0 1 2 0l.15.08a2 2 0 0 0 2.73-.73l.22-.39a2 2 0 0 0-.73-2.73l-.15-.08a2 2 0 0 1-1-1.74v-.5a2 2 0 0 1 1-1.74l.15-.09a2 2 0 0 0 .73-2.73l-.22-.38a2 2 0 0 0-2.73-.73l-.15.08a2 2 0 0 1-2 0l-.43-.25a2 2 0 0 1-1-1.73V4a2 2 0 0 0-2-2Z\"/><circle cx=\"12\" cy=\"12\" r=\"3\"/>",
    ),
    (
        "pin",
        "<line x1=\"12\" y1=\"17\" x2=\"12\" y2=\"22\"/><path d=\"M5 17h14v-1.76a2 2 0 0 0-1.11-1.79l-1.78-.9A2 2 0 0 1 15 10.76V6h1a2 2 0 0 0 0-4H8a2 2 0 0 0 0 4h1v4.76a2 2 0 0 1-1.11 1.79l-1.78.9A2 2 0 0 0 5 15.24Z\"/>",
    ),
    (
        "expand",
        "<path d=\"M15 3h6v6\"/><path d=\"M9 21H3v-6\"/><path d=\"m21 3-7 7\"/><path d=\"m3 21 7-7\"/>",
    ),
    ("minus", "<path d=\"M5 12h14\"/>"),
    (
        "resize",
        "<path d=\"M21 15v6h-6\"/><path d=\"m21 21-6-6\"/><path d=\"M3 9V3h6\"/><path d=\"m3 3 6 6\"/>",
    ),
    (
        "close",
        "<path d=\"M18 6 6 18\"/><path d=\"m6 6 12 12\"/>",
    ),
    (
        "bold",
        "<path d=\"M6 4h8a4 4 0 0 1 0 8H6z\"/><path d=\"M6 12h9a4 4 0 0 1 0 8H6z\"/>",
    ),
    (
        "italic",
        "<path d=\"M19 4h-9\"/><path d=\"M14 20H5\"/><path d=\"M15 4 9 20\"/>",
    ),
    (
        "underline",
        "<path d=\"M6 4v6a6 6 0 0 0 12 0V4\"/><path d=\"M4 20h16\"/>",
    ),
    (
        "text-highlight",
        "<path d=\"M12 3 8 14h8l-4-11Z\"/><path d=\"M4 20h16\"/><path d=\"M6 16h12\"/>",
    ),
    (
        "marker",
        "<path d=\"M12 20h9\"/><path d=\"M16.5 3.5a2.12 2.12 0 0 1 3 3L7 19l-4 1 1-4Z\"/>",
    ),
    (
        "eraser",
        "<path d=\"m7 21-4-4a2 2 0 0 1 0-2.8l9.6-9.6a2 2 0 0 1 2.8 0l4 4a2 2 0 0 1 0 2.8L13.8 20H7Z\"/><path d=\"M22 21H7\"/><path d=\"m5 11 9 9\"/>",
    ),
    (
        // Text-selection cursor, so drawing tools are not a one-way door.
        "cursor",
        "<path d=\"m4 4 6.6 15.6 2.3-6.7 6.7-2.3L4 4Z\"/>",
    ),
];

fn tone_color(tone: &str) -> &'static str {
    match tone {
        "light" => LIGHT,
        "muted" => MUTED,
        "accent" => ACCENT,
        "purple" => PURPLE,
        _ => DARK,
    }
}

/// Asset path understood by `IconAssets` and `gpui::svg()`.
pub fn icon_path(name: &str, tone: &str) -> SharedString {
    SharedString::from(format!("icons/{}/{}", name, tone))
}

pub struct IconAssets;

impl AssetSource for IconAssets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        let Some(rest) = path.strip_prefix("icons/") else {
            return Ok(None);
        };
        let Some((name, tone)) = rest.split_once('/') else {
            return Ok(None);
        };
        let Some(body) = ICONS
            .iter()
            .find(|(icon_name, _)| *icon_name == name)
            .map(|(_, body)| *body)
        else {
            return Ok(None);
        };
        let svg = format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"24\" height=\"24\" viewBox=\"0 0 24 24\" fill=\"none\" stroke=\"{}\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\">{}</svg>",
            tone_color(tone),
            body
        );
        Ok(Some(Cow::Owned(svg.into_bytes())))
    }

    fn list(&self, _path: &str) -> Result<Vec<SharedString>> {
        Ok(ICONS
            .iter()
            .map(|(name, _)| SharedString::from(format!("icons/{}/dark", name)))
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_icon_renders_vector_paths() {
        let assets = IconAssets;
        for (name, _) in ICONS {
            let bytes = assets
                .load(&format!("icons/{}/dark", name))
                .expect("load icon")
                .expect("icon exists");
            let svg = String::from_utf8(bytes.into_owned()).expect("utf8 svg");
            assert!(svg.starts_with("<svg"), "{name} is not an SVG document");
            assert!(
                svg.contains("<path") || svg.contains("<rect") || svg.contains("<circle") || svg.contains("<line"),
                "{name} has no vector geometry"
            );
        }
    }

    #[test]
    fn tones_produce_distinct_stroke_colours() {
        let assets = IconAssets;
        let dark = String::from_utf8(
            assets.load("icons/pin/dark").unwrap().unwrap().into_owned(),
        )
        .unwrap();
        let light = String::from_utf8(
            assets.load("icons/pin/light").unwrap().unwrap().into_owned(),
        )
        .unwrap();
        assert_ne!(dark, light);
        assert!(dark.contains(DARK));
        assert!(light.contains(LIGHT));
    }
}
