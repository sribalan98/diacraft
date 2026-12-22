//! One direction of a cut: the strip of a page that each sheet of paper holds.
//!
//! A sheet holds its whole length of the page, out to the paper's edges. The next sheet starts that length less both margins further along, so two neighbouring
//! sheets share a band as wide as the two margins together. A page no longer than a sheet takes one.

use super::MIN_PRINTABLE_INCHES;

/// How far past a sheet's length a page may reach and still take no further sheet, in inches: the rounding of a size that a file holds (a page of 210 by
/// 297 mm written as 8.268 by 11.693 inches is one A4 sheet), not a sliver of drawing.
pub const SHEET_TOLERANCE: f64 = 0.002;

/// Across, a sheet's width and its left and right margins; down, its height and its top and bottom margins. Paper inches.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Way {
    /// The sheet's length.
    pub sheet: f64,
    /// The margin where the page starts: left, or top.
    pub near: f64,
    /// The margin at the other edge: right, or bottom.
    pub far: f64,
}

impl Way {
    /// How far along the page the next sheet starts.
    pub fn step(self) -> f64 {
        self.sheet - self.near - self.far
    }

    /// The sheets a length of `printed` inches takes, at least 1: one when it is no longer than the sheet, else `ceil((printed − near − far) / step)`. A
    /// length that is not a number, or margins that leave no step, take more sheets than any print may.
    pub fn sheets(self, printed: f64) -> u64 {
        let step = self.step();
        if !(printed.is_finite() && step > 0.0) {
            return u64::MAX;
        }
        if printed <= self.sheet + SHEET_TOLERANCE {
            return 1;
        }
        // The cast saturates.
        ((printed - self.near - self.far - SHEET_TOLERANCE) / step).ceil().max(1.0) as u64
    }

    /// The length of page that `sheets` sheets hold together: `sheets · step + near + far`.
    pub fn covered(self, sheets: u32) -> f64 {
        f64::from(sheets) * self.step() + self.near + self.far
    }

    /// The length that `sheets` sheets hold inside their margins: `sheets · step`. A fit to sheets fills it.
    pub fn inside(self, sheets: u32) -> f64 {
        f64::from(sheets) * self.step()
    }

    /// This way without margins when they leave less than [`MIN_PRINTABLE_INCHES`] of the sheet, so that a count of sheets still has an answer where a
    /// print is refused.
    pub fn usable(self) -> Way {
        if self.step() >= MIN_PRINTABLE_INCHES { self } else { Way { near: 0.0, far: 0.0, ..self } }
    }
}
