//! What a cell would be if its sheet did not hold it.

use super::{Resolved, Resolver, Source};
use crate::sheet::CellAddr;
use crate::sheet::sheet_ref::SheetRef;

impl<'a> Resolver<'a> {
    /// [`Resolver::resolve`] as it would answer if the sheet held no cell of its own at `addr`: what the cell inherits, from its master, a style or the default.
    pub fn resolve_inherited(&self, sheet: &SheetRef, addr: &CellAddr) -> Option<Resolved<'a>> {
        self.resolve_from(sheet, addr, true)
    }

    /// Whether the cell at `addr` would be found somewhere if the sheet held no cell of its own there: the master, a style.
    pub fn inherits(&self, sheet: &SheetRef, addr: &CellAddr) -> bool {
        self.resolve_inherited(sheet, addr).is_some_and(|r| r.formula.source != Source::Default)
    }
}
