//! The units of an item's points and widths: pixels for clips, inches for an item, EMUs for an item drawn with a dashed pen.

use crate::limits::{PIXELS_PER_INCH, TWIPS_PER_INCH, TWIPS_PER_PIXEL};

/// EMUs to an inch.
pub(crate) const EMU_PER_INCH: f64 = 914_400.0;

/// The units of an item's points and widths: pixels for clips, inches for an item, EMUs for an item drawn with a dashed pen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Unit {
    Px,
    Inch,
    Emu,
}

impl Unit {
    /// `v` twips in this unit.
    pub(crate) fn of_twips(self, v: f64) -> f64 {
        match self {
            Unit::Px => v / f64::from(TWIPS_PER_PIXEL),
            Unit::Inch => v / TWIPS_PER_INCH,
            // 914,400 / 1,440 = 635 EMUs to a twip.
            Unit::Emu => v * (EMU_PER_INCH / TWIPS_PER_INCH),
        }
    }

    /// The world transform that takes this unit to the reference device's pixels.
    #[expect(clippy::cast_possible_truncation, reason = "the unit's scale is 1, 96 or 96 / EMU_PER_INCH, inside f32's range")]
    pub(crate) fn matrix(self) -> [f32; 6] {
        let k = match self {
            Unit::Px => 1.0,
            Unit::Inch => f64::from(PIXELS_PER_INCH),
            Unit::Emu => f64::from(PIXELS_PER_INCH) / EMU_PER_INCH,
        };
        let k = k as f32;
        [k, 0.0, 0.0, k, 0.0, 0.0]
    }
}
