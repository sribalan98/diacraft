//! Where a cell is: its sheet and its place on it.

use diacraft_doc::{CellAddr, SheetRef};

/// Where a cell is: its sheet and its place on it.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct CellAddress {
    pub sheet: SheetRef,
    pub addr: CellAddr,
}

impl CellAddress {
    pub fn new(sheet: SheetRef, addr: CellAddr) -> CellAddress {
        CellAddress { sheet, addr }
    }
}
