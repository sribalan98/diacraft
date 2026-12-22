//! A part of a page, in inches from its lower left corner, y up.

/// A part of a page, in inches from its lower left corner, y up.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Coverage {
    pub x0: f64,
    pub y0: f64,
    pub x1: f64,
    pub y1: f64,
}

impl Coverage {
    /// Whether `other` lies inside this, to within `tolerance` inches.
    pub fn holds(&self, other: &Coverage, tolerance: f64) -> bool {
        self.x0 <= other.x0 + tolerance && self.y0 <= other.y0 + tolerance && self.x1 >= other.x1 - tolerance && self.y1 >= other.y1 - tolerance
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/canvas/picture/coverage/tests.rs"]
mod tests;
