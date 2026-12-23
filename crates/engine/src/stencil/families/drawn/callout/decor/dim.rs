//! What a design is made at: its box and the units to an inch of the page (all in drawing units).

use super::{PIXEL, number_text};

/// What a design is made at: its box and the units to an inch of the page (all in drawing units).
#[derive(Clone, Copy, Debug)]
pub(in crate::stencil::families::drawn::callout) struct Dim {
    pub width: f64,
    pub height: f64,
    pub units: f64,
}

impl Dim {
    /// `n` recipe pixels, in drawing units.
    pub(super) fn pixels(&self, n: f64) -> f64 {
        n * PIXEL * self.units
    }

    /// `n` recipe pixels, as a number in a formula.
    pub(super) fn px(&self, n: f64) -> String {
        number_text(self.pixels(n))
    }
}
