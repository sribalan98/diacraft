//! A number literal.

use diacraft_units::{Quantity, Unit};

use super::ImplicitMeasure;

/// A number literal. It holds the numbers as written, never negative (a sign before a number is a [`UnaryOp`](super::UnaryOp)) and always
/// finite. [`Number::quantity`] gives the stored value.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Number {
    /// A number with one unit or none (`Unit::Unitless`): `12`, `2.54 cm`, `3 IN^2`. `power` is the whole power written
    /// straight after the unit, which belongs to the unit: `3 IN^2` is three square inches, where `(3 IN)^2`
    /// is the operator on a literal. A power may be negative and is not range-checked here (`#DIM!` is given elsewhere).
    Measured {
        /// The number as written.
        value: f64,
        /// The unit written after it.
        unit: Unit,
        /// The power of the unit, if one was written.
        power: Option<i32>,
    },
    /// `3[cm,D]`: a unit that follows the document's default for a measure. The number is in `unit`.
    Implicit {
        /// The number as written.
        value: f64,
        /// The unit written.
        unit: Unit,
        /// The measure whose default applies.
        measure: ImplicitMeasure,
    },
    /// `8FT 4IN`.
    FeetInches {
        /// Feet.
        feet: f64,
        /// Inches.
        inches: f64,
    },
    /// `10°15'30"`; minutes and seconds are 0 when not written.
    DegreesMinutesSeconds {
        /// Degrees.
        degrees: f64,
        /// Minutes.
        minutes: f64,
        /// Seconds.
        seconds: f64,
    },
    /// `2C4`: ciceros then didots.
    CiceroDidot {
        /// Ciceros.
        ciceros: f64,
        /// Didots.
        didots: f64,
    },
    /// `3P6`: picas then points.
    PicaPoints {
        /// Picas.
        picas: f64,
        /// Points.
        points: f64,
    },
}

impl Number {
    /// A plain number: no unit.
    pub const fn plain(value: f64) -> Number {
        Number::Measured { value, unit: Unit::Unitless, power: None }
    }

    /// The number with one unit and no power.
    pub const fn with_unit(value: f64, unit: Unit) -> Number {
        Number::Measured { value, unit, power: None }
    }

    /// The stored value and the unit it shows in, or `None` for a multidimensional literal (`3 IN^2`), whose dimension the
    /// evaluator tracks (and the note on `Quantity`).
    ///
    /// An implicit literal gives the number in the unit written: which unit it is shown in follows the document's default
    /// for [`ImplicitMeasure`], which the evaluator knows. A `DT` literal is stored as written, like `DL`:
    /// the units table has it so, and nothing here treats it apart.
    pub fn quantity(&self) -> Option<Quantity> {
        match *self {
            Number::Measured { power: Some(_), .. } => None,
            Number::Measured { value, unit, power: None } | Number::Implicit { value, unit, .. } => Some(Quantity::from_value(value, unit)),
            Number::FeetInches { feet, inches } => Some(Quantity::feet_inches(feet, inches)),
            Number::DegreesMinutesSeconds { degrees, minutes, seconds } => Some(Quantity::degrees_minutes_seconds(degrees, minutes, seconds)),
            Number::CiceroDidot { ciceros, didots } => Some(Quantity::cicero_didot(ciceros, didots)),
            Number::PicaPoints { picas, points } => Some(Quantity::pica_points(picas, points)),
        }
    }
}
