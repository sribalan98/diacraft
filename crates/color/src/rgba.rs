//! An sRGB colour with straight alpha, components 0–255.

use serde::{Deserialize, Serialize};

/// An sRGB colour with straight alpha, components 0–255.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Rgba {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Rgba {
    pub const BLACK: Rgba = Rgba::rgb(0, 0, 0);
    pub const WHITE: Rgba = Rgba::rgb(255, 255, 255);
    pub const TRANSPARENT: Rgba = Rgba { r: 0, g: 0, b: 0, a: 0 };

    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Rgba { r, g, b, a: 255 }
    }
    #[expect(clippy::self_named_constructors, reason = "the sibling apps' name for it; the colour crate's callers are copied from them")]
    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Rgba { r, g, b, a }
    }
    /// `RRGGBB` or `#RRGGBB` (also `RRGGBBAA`).
    pub fn from_hex(s: &str) -> Option<Self> {
        let s = s.trim();
        let s = s.strip_prefix('#').unwrap_or(s);
        if !s.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        let byte = |i: usize| s.get(i..i + 2).and_then(|h| u8::from_str_radix(h, 16).ok());
        match s.len() {
            6 => Some(Rgba::rgb(byte(0)?, byte(2)?, byte(4)?)),
            8 => Some(Rgba::rgba(byte(0)?, byte(2)?, byte(4)?, byte(6)?)),
            3 => {
                let n = |i: usize| s.get(i..i + 1).and_then(|h| u8::from_str_radix(h, 16).ok()).map(|v| v * 17);
                Some(Rgba::rgb(n(0)?, n(1)?, n(2)?))
            }
            _ => None,
        }
    }
    /// `RRGGBB` uppercase (no alpha).
    pub fn hex(&self) -> String {
        format!("{:02X}{:02X}{:02X}", self.r, self.g, self.b)
    }
    /// How much of what is behind this colour shows through it, from 0 to 1, to three places: what the `Trans` cells of a ShapeSheet hold.
    pub fn transparency(self) -> f64 {
        ((1.0 - f64::from(self.a) / 255.0) * 1_000.0).round() / 1_000.0
    }
    pub fn with_alpha(self, a: u8) -> Self {
        Rgba { a, ..self }
    }
    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "clamped to 0..=1 and rounded, so 0..=255")]
    pub fn from_f64(r: f64, g: f64, b: f64, a: f64) -> Self {
        let c = |v: f64| if v.is_finite() { (v.clamp(0.0, 1.0) * 255.0).round() as u8 } else { 0 };
        Rgba { r: c(r), g: c(g), b: c(b), a: c(a) }
    }
    /// Relative luminance (WCAG), 0–1.
    pub fn luminance(self) -> f64 {
        let lin = |c: u8| {
            let v = c as f64 / 255.0;
            if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * lin(self.r) + 0.7152 * lin(self.g) + 0.0722 * lin(self.b)
    }
    /// WCAG contrast ratio between two colours (1–21).
    pub fn contrast(self, other: Rgba) -> f64 {
        let (a, b) = (self.luminance(), other.luminance());
        let (hi, lo) = if a > b { (a, b) } else { (b, a) };
        (hi + 0.05) / (lo + 0.05)
    }
    pub fn to_hsl(self) -> (f64, f64, f64) {
        let r = self.r as f64 / 255.0;
        let g = self.g as f64 / 255.0;
        let b = self.b as f64 / 255.0;
        let max = r.max(g).max(b);
        let min = r.min(g).min(b);
        let l = (max + min) / 2.0;
        if (max - min).abs() < 1e-12 {
            return (0.0, 0.0, l);
        }
        let d = max - min;
        let s = if l > 0.5 { d / (2.0 - max - min) } else { d / (max + min) };
        let h = if (max - r).abs() < 1e-12 {
            (g - b) / d + if g < b { 6.0 } else { 0.0 }
        } else if (max - g).abs() < 1e-12 {
            (b - r) / d + 2.0
        } else {
            (r - g) / d + 4.0
        };
        (h * 60.0, s, l)
    }
    /// Linear interpolation (straight alpha).
    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "rounded and clamped to 0 to 255")]
    pub fn lerp(self, o: Rgba, t: f64) -> Rgba {
        let t = if t.is_finite() { t.clamp(0.0, 1.0) } else { 0.0 };
        let m = |a: u8, b: u8| (a as f64 + (b as f64 - a as f64) * t).round().clamp(0.0, 255.0) as u8;
        Rgba { r: m(self.r, o.r), g: m(self.g, o.g), b: m(self.b, o.b), a: m(self.a, o.a) }
    }
    /// The grey of the same lightness: red, green and blue each become the [`luma`] of the three, and alpha is kept. What a print in black and
    /// white draws for every colour.
    pub const fn gray(self) -> Rgba {
        let y = luma(self.r, self.g, self.b);
        Rgba { r: y, g: y, b: y, a: self.a }
    }
}

impl Default for Rgba {
    fn default() -> Self {
        Rgba::BLACK
    }
}

/// The luma of an sRGB colour, 0 to 255: `Y' = 0.299 R' + 0.587 G' + 0.114 B'`, the weights of ITU-R BT.601 on the encoded values, in
/// thousandths and rounded half up, in whole numbers so that it is the same on every machine. It lies between the least and the most of the
/// three (the weights add up to 1), so a grey (`r == g == b`) is its own luma.
#[expect(clippy::cast_possible_truncation, reason = "the quotient is at most 255, checked above")]
pub const fn luma(r: u8, g: u8, b: u8) -> u8 {
    // At most 1000 * 255 + 500 before the division: no overflow, and the quotient is at most 255.
    let y = (299 * r as u32 + 587 * g as u32 + 114 * b as u32 + 500) / 1000;
    if y > 255 { 255 } else { y as u8 }
}

/// Turns pixels of four bytes (red, green, blue, alpha) to their [`luma`] in place, alpha kept. Straight or premultiplied alike: the luma is a
/// weighted mean, so a premultiplied pixel (no channel above its alpha) stays one, and turning pixels after they were blended gives what
/// turning each colour before would. Bytes past the last whole pixel are left as they are.
pub fn gray_pixels(rgba: &mut [u8]) {
    for [r, g, b, _] in rgba.as_chunks_mut::<4>().0 {
        let y = luma(*r, *g, *b);
        (*r, *g, *b) = (y, y, y);
    }
}

#[cfg(kani)]
#[path = "../../../kani-tests/crates/color/src/rgba/kani_proofs.rs"]
mod kani_proofs;
