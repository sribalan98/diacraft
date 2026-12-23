//! A seam for the tests of this crate and the diagnostic: the areas of a glyph's contours.

use super::{Outline, contour_areas_of};

impl Outline {
    /// The area each contour encloses, in square font units, positive for a contour drawn counter-clockwise (y up), the first `most` of them:
    /// for a diagnostic of what a glyph draws. Empty for a blank or broken outline.
    pub fn contour_areas(&self, most: usize) -> Vec<f64> {
        let Outline::Drawn(path) = self else { return Vec::new() };
        let mut out = Vec::new();
        contour_areas_of(path, |area| {
            if out.len() < most {
                out.push(area);
            }
            out.len() < most
        });
        out
    }
}
