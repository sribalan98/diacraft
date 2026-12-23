//! What the catalogue knows of one cell.

use super::CellClass;
use crate::ValueKind;

/// What the catalogue knows of one cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CellInfo {
    pub class: CellClass,
    /// The kind of value, which gives the default of a cell found nowhere.
    pub kind: ValueKind,
    /// The formula a missing cell reads instead of that default: the seven `Text Transform` cells
    /// ) and the two picture size cells.
    /// `calc` evaluates it on the sheet that asked.
    pub default_formula: Option<&'static str>,
    /// Whether the catalogue lists the cell at all.
    pub listed: bool,
}

impl CellInfo {
    pub(super) const UNLISTED: CellInfo = CellInfo { class: CellClass::Unlisted, kind: ValueKind::Scalar, default_formula: None, listed: false };
}
