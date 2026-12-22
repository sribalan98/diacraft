//! Where a cell is in a sheet: directly under it, directly under a section, or in a row of a section.

use super::{RowKey, SectionKey};
use crate::sheet::name::CellName;

/// Where a cell is in a sheet: directly under it, directly under a section, or in a row of a section.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct CellAddr {
    pub section: Option<SectionKey>,
    pub row: Option<RowKey>,
    pub cell: CellName,
}

impl CellAddr {
    /// A cell directly under the sheet: `PinX`.
    pub fn direct(cell: &str) -> CellAddr {
        CellAddr { section: None, row: None, cell: CellName::new(cell) }
    }

    /// A cell directly under a section: `NoFill` of a `Geometry` section.
    pub fn in_section(section: &str, ix: Option<u32>, cell: &str) -> CellAddr {
        CellAddr { section: Some(SectionKey::new(section, ix)), row: None, cell: CellName::new(cell) }
    }

    /// A cell in a row of a section: the `X` of `Geometry` row 2.
    pub fn in_row(section: &str, ix: Option<u32>, row: RowKey, cell: &str) -> CellAddr {
        CellAddr { section: Some(SectionKey::new(section, ix)), row: Some(row), cell: CellName::new(cell) }
    }

    /// A cell from its section, row and name: directly under the sheet with no section, under the section with no row, else in the row.
    pub fn at(section: Option<(&str, Option<u32>)>, row: Option<&RowKey>, name: &str) -> CellAddr {
        match (section, row) {
            (None, _) => CellAddr::direct(name),
            (Some((section, ix)), None) => CellAddr::in_section(section, ix, name),
            (Some((section, ix)), Some(row)) => CellAddr::in_row(section, ix, row.clone(), name),
        }
    }
}
