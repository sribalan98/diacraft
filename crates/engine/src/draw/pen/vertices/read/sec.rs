//! A `Geometry` section.

use super::vr::Vr;
use crate::draw::shapeops::CRow;

/// A `Geometry` section.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Sec {
    /// The section's `IX`.
    pub ix: u32,
    pub no_show: bool,
    /// A row the section holds is one this edit cannot read or keep (an `InfiniteLine`, a row of a type it does not know): the section is shown and not edited.
    pub unkept: Option<String>,
    pub rows: Vec<Vr>,
}

impl Sec {
    /// Whether the path ends where it began: a closing row on the first vertex (an `Ellipse` is whole).
    pub(crate) fn closed(&self) -> bool {
        if matches!(self.rows.as_slice(), [only] if matches!(only.row, CRow::Ellipse { .. })) {
            return true;
        }
        let (Some(first), Some(last)) = (self.rows.first().and_then(Vr::end), self.rows.last().and_then(Vr::end)) else { return false };
        let scale = 1.0 + first.x.abs().max(first.y.abs());
        self.rows.len() > 2 && first.distance(last) <= 1.0e-9 * scale
    }

    pub(crate) fn position(&self, row: u32) -> Option<usize> {
        self.rows.iter().position(|r| r.ix == row)
    }
}
