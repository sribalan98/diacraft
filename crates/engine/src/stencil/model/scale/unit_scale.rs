//! The scale of one unit variant, what it rests on and how a size reads.

use super::grade::Grade;
use super::{Basis, Ratio};

/// The scale of one unit variant, what it rests on and how a size reads.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct UnitScale {
    pub ratio: Ratio,
    pub basis: Basis,
    pub grade: Grade,
    /// What the scale rests on, in plain words (a string is data that ships: no requirement id or file name of the specifications, which the export refuses).
    pub source: &'static str,
}

impl UnitScale {
    /// A scale whose masters' sizes are sizes on paper.
    pub(crate) const fn paper(ratio: Ratio, grade: Grade, source: &'static str) -> UnitScale {
        UnitScale { ratio, basis: Basis::Paper, grade, source }
    }

    /// A scale whose masters' sizes are in drawing units.
    pub(crate) const fn drawing(ratio: Ratio, grade: Grade, source: &'static str) -> UnitScale {
        UnitScale { ratio, basis: Basis::Drawing, grade, source }
    }

    /// 1:1, a size on paper and in drawing units alike.
    pub(crate) const fn one(grade: Grade, source: &'static str) -> UnitScale {
        UnitScale { ratio: Ratio::ONE, basis: Basis::Drawing, grade, source }
    }
}
