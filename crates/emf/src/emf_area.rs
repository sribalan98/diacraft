//! The part of the paper a picture covers: its corners in inches from the page's lower-left corner, and its size in whole pixels at 96 to the inch, the size of the copy's PNG.

use kurbo::Affine;

use crate::limits::{PIXELS_PER_INCH, TWIPS_PER_INCH};

/// The part of the paper a picture covers: its corners in inches from the page's lower-left corner, and its size in whole pixels at
/// 96 to the inch, the size of the copy's PNG.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EmfArea {
    pub left: f64,
    pub bottom: f64,
    pub right: f64,
    pub top: f64,
}

impl EmfArea {
    /// The width and height in whole pixels: inches times 96, less 10⁻⁶, rounded up and at least 1 (the PNG's own size). `None` when a side is
    /// not a number.
    pub fn pixels(&self) -> Option<(f64, f64)> {
        let ppi = f64::from(PIXELS_PER_INCH);
        let (w, h) = ((self.right - self.left) * ppi, (self.top - self.bottom) * ppi);
        if !(w.is_finite() && h.is_finite()) {
            return None;
        }
        Some(((w - 1.0e-6).ceil().max(1.0), (h - 1.0e-6).ceil().max(1.0)))
    }

    /// Paper inches (y up) to twips (y down) from the area's top-left corner.
    pub fn to_twips(&self) -> Affine {
        Affine::new([TWIPS_PER_INCH, 0.0, 0.0, -TWIPS_PER_INCH, -self.left * TWIPS_PER_INCH, self.top * TWIPS_PER_INCH])
    }
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/emf/src/emf_area/tests.rs"]
mod tests;
