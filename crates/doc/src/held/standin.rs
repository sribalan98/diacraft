//! The pictures a drawing holds that are not drawn from their own bytes, SVG and WebP, and the PNG that stands in for one.
//!
//! * **Which bytes** ([`Original`]): judged by the bytes. A WebP is a RIFF file with `WEBP` at bytes 8 to 11; an SVG is text whose root element
//!   is `svg` in the SVG namespace (or in none, which DiaCraft's SVG reader takes too).
//! * **The stand-in** ([`StandIns`]): the PNG that is shown, and written beside the original in `.odg` and VSDX files. A cache beside the pictures
//!   and never content: two documents are equal whatever it holds, and no format of DiaCraft's own stores it (the engine draws it again).

mod original;
mod stand_ins;

pub use original::{Original, is_svg, is_webp};
pub use stand_ins::StandIns;

/// The pixels to the inch of a drawn stand-in.
pub(crate) const STAND_IN_PPI: f64 = 150.0;

/// The longest side of a drawn stand-in, in pixels.
pub(crate) const STAND_IN_MAX_SIDE: u32 = 4096;

/// The size in pixels of the stand-in of a frame `width` by `height` inches on paper: `STAND_IN_PPI` pixels to the inch, the longer side at most
/// `STAND_IN_MAX_SIDE` and each side at least 1.
pub fn stand_in_pixels(width: f64, height: f64) -> (u32, u32) {
    let pixels = |inches: f64| {
        let px = inches.abs() * STAND_IN_PPI;
        if px.is_finite() { px } else { 0.0 }
    };
    let (w, h) = (pixels(width), pixels(height));
    let longer = w.max(h);
    let most = f64::from(STAND_IN_MAX_SIDE);
    let scale = if longer > most { most / longer } else { 1.0 };
    // Finite and clamped before the cast.
    let side = |v: f64| (v * scale).round().clamp(1.0, most) as u32;
    (side(w), side(h))
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/doc/src/held/standin/tests.rs"]
mod tests;
