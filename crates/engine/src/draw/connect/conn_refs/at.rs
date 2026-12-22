//! A cell's place and its section and row, for the words of a refusal and the marker's skip.

use diacraft_doc::{CellAddr, CellName, Row, Section};

use super::Spot;
use crate::draw::conn_marker::MARKER_ROW;

/// A cell's place and its section and row, for the words of a refusal and the marker's skip.
pub(super) struct At<'a> {
    pub(super) spot: Spot,
    pub(super) section: Option<&'a Section>,
    pub(super) row: Option<&'a Row>,
}

impl At<'_> {
    /// Whether this is the cell `User.DiaCraftAddedPoints.Value`.
    pub(super) fn is_marker(&self, name: &CellName) -> bool {
        name.as_str() == "Value"
            && self.section.is_some_and(|s| s.name.as_str() == "User")
            && self.row.is_some_and(|r| r.name.as_deref() == Some(MARKER_ROW))
    }

    /// The cell as a reference spells it, for the words of a refusal.
    pub(super) fn address(&self, name: &CellName) -> CellAddr {
        let direct = || CellAddr::direct(name.as_str());
        match (self.section, self.row) {
            (None, _) => direct(),
            (Some(section), None) => CellAddr::in_section(section.name.as_str(), section.ix, name.as_str()),
            (Some(section), Some(row)) => match row.key(section.name.as_str()) {
                Some(key) => CellAddr::in_row(section.name.as_str(), section.ix, key, name.as_str()),
                None => direct(),
            },
        }
    }
}
