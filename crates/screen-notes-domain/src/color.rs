use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Color {
    pub const fn new(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    /// Packed 0xRRGGBB value accepted by GPUI's `rgb()` helper.
    pub const fn to_gpu_rgb(self) -> u32 {
        ((self.r as u32) << 16) | ((self.g as u32) << 8) | (self.b as u32)
    }

    pub const fn with_alpha(self, a: u8) -> Self {
        Self {
            r: self.r,
            g: self.g,
            b: self.b,
            a,
        }
    }
}

/// Soft pastel note colours matching the supplied card design reference.
pub struct NotePalette;

impl NotePalette {
    pub const BUTTER: Color = Color::new(0xFD, 0xEB, 0x8B, 0xFF);
    pub const LILAC: Color = Color::new(0xE8, 0xDD, 0xF7, 0xFF);
    pub const MINT: Color = Color::new(0xD7, 0xEF, 0xD9, 0xFF);
    pub const SKY: Color = Color::new(0xD6, 0xEA, 0xF7, 0xFF);
    pub const ROSE: Color = Color::new(0xF9, 0xD9, 0xE6, 0xFF);
    pub const PAPER: Color = Color::new(0xFA, 0xFA, 0xF7, 0xFF);
    pub const INK: Color = Color::new(0x25, 0x29, 0x2E, 0xFF);
    /// Yellow text highlight used by the card design reference.
    pub const HIGHLIGHT: Color = Color::new(0xFF, 0xE1, 0x66, 0xFF);

    pub const fn all() -> [Color; 6] {
        [
            Self::BUTTER,
            Self::LILAC,
            Self::MINT,
            Self::SKY,
            Self::ROSE,
            Self::PAPER,
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packing_matches_expected_rgb() {
        assert_eq!(Color::new(0x12, 0x34, 0x56, 0xFF).to_gpu_rgb(), 0x123456);
    }

    #[test]
    fn palette_has_distinct_colours() {
        let all = NotePalette::all();
        for (i, first) in all.iter().enumerate() {
            for second in all.iter().skip(i + 1) {
                assert_ne!(first, second);
            }
        }
    }
}
