//! A page length in its observed display unit, or a unitless numeric cell.

use diacraft_units::Unit;

/// A page length in its observed display unit, or a unitless numeric cell.
#[derive(Clone, Copy, Debug)]
pub struct Measure(pub f64, pub Option<Unit>);

impl Measure {
    pub fn internal(self) -> f64 {
        self.1.map_or(self.0, |unit| unit.to_internal(self.0))
    }
}

pub(super) const fn foot(n: f64) -> Measure {
    Measure(n, Some(Unit::Foot))
}

pub(super) const fn metre(n: f64) -> Measure {
    Measure(n, Some(Unit::Metre))
}

pub(super) const fn cm(n: f64) -> Measure {
    Measure(n, Some(Unit::Centimetre))
}

pub(super) const fn pt(n: f64) -> Measure {
    Measure(n, Some(Unit::Point))
}
