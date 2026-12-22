//! The sketch cells of a shape as a drawing uses them, clamped.

/// The most points one segment gets.
const MAX_AMOUNT: f64 = 25.0;
/// What an amount that is not a number draws as.
const AMOUNT_OF_NO_NUMBER: u8 = 5;
/// The most the line widens, in inches: 50 pt.
const MAX_LINE_WEIGHT_IN: f64 = 50.0 / 72.0;

/// The sketch cells of a shape as a drawing uses them, clamped. The file keeps what it holds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Cells {
    /// `SketchAmount`: the points of each segment, 0 to 25.
    pub amount: u8,
    /// `SketchLineChange`: how far the stroke's points move, 0 to 1 of the step between them.
    pub line_change: f64,
    /// `SketchFillChange`: the same for the fill outline.
    pub fill_change: f64,
    /// `SketchLineWeight`: what the line widens by, 0 to 50 pt, in drawing units as the cell holds it (the page's scale brings it to paper).
    pub line_weight: f64,
    /// `SketchSeed`: its whole part, modulo 65,536. [`seed_for`](crate::painting::effects::sketch::seed_for) says what the generator takes.
    pub seed: u16,
}

impl Cells {
    /// The cells clamped from the numbers the sheet holds. A value that is not a finite number (an error value among them) draws as 5 for
    /// the amount and 0 for the rest.
    pub(crate) fn clamped(amount: f64, line_change: f64, fill_change: f64, line_weight: f64, seed: f64) -> Cells {
        let held = |v: f64, most: f64| if v.is_finite() { v.clamp(0.0, most) } else { 0.0 };
        Cells {
            amount: if amount.is_finite() { amount.round().clamp(0.0, MAX_AMOUNT) as u8 } else { AMOUNT_OF_NO_NUMBER },
            line_change: held(line_change, 1.0),
            fill_change: held(fill_change, 1.0),
            line_weight: held(line_weight, MAX_LINE_WEIGHT_IN),
            seed: if seed.is_finite() { seed.trunc().rem_euclid(65_536.0) as u16 } else { 0 },
        }
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/render/src/painting/effects/sketch/cells/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../../kani-tests/crates/render/src/painting/effects/sketch/cells/kani_proofs.rs"]
mod kani_proofs;
