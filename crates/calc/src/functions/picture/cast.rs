//! A cast: the unit a unit-free value is read in, and the unit shown.

use diacraft_units::Unit;

use super::Dst;

/// A cast: the unit a unit-free value is read in, and the unit shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Cast {
    pub src: Option<Unit>,
    pub dst: Dst,
}

impl Cast {
    pub(crate) const NONE: Cast = Cast { src: None, dst: Dst::Own };
}
