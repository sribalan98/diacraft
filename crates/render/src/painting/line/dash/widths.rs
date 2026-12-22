//! How wide a line is on paper, in each sense a drawing needs.

/// A quarter point, in paper inches: what a weight of 0 stands for in a vector export, and in the dash lists of a raster.
const ZERO_WEIGHT: f64 = 0.25 / 72.0;

/// How wide a line is on paper, in each sense a drawing needs.
///
/// **A line is drawn at least as wide as its target can show.** A raster target cannot draw a stroke narrower than a pixel at its weight:
/// the stroke comes out as a faint grey a third as dark as the line's colour. So it draws one a pixel wide, in the line's full colour, and
/// the weight stays what it was for everything else: the size of a line end and the unit of the dashes are the line's
/// own weight, not the width it is drawn at. A writer of SVG or PDF draws the weight as it is and leaves the pixels to the reader.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Widths {
    /// The weight the cell holds, in paper inches, or 0 for a weight of 0 (the unit `S` of a line end takes weight 0).
    pub weight: f64,
    /// The unit of the dash lists, in paper inches: the weight, or for a weight of 0 a quarter point (dash lists take 0.25 points).
    pub unit: f64,
    /// The width the stroke is drawn at, in paper inches.
    pub drawn: f64,
}

impl Widths {
    /// The widths of a line of `weight` paper inches (not negative) on a target whose narrowest stroke is `hairline` paper inches (0 for none).
    ///
    /// A weight of 0 draws one device pixel on a target that has one, at any zoom, and a quarter point on one that has not.
    pub(crate) fn of(weight: f64, hairline: f64) -> Widths {
        let weight = if weight.is_finite() && weight > 0.0 { weight } else { 0.0 };
        let hairline = if hairline.is_finite() && hairline > 0.0 { hairline } else { 0.0 };
        if weight > 0.0 {
            Widths { weight, unit: weight, drawn: weight.max(hairline) }
        } else {
            Widths { weight: 0.0, unit: ZERO_WEIGHT, drawn: if hairline > 0.0 { hairline } else { ZERO_WEIGHT } }
        }
    }
}
