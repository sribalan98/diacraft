//! Where a cell is, for the lookup of what it resolves to.

use diacraft_doc::{RowKey, SheetRef};

/// Where a cell is, for the lookup of what it resolves to.
pub(super) struct Place<'p> {
    pub(super) sheets: &'p (SheetRef, SheetRef),
    pub(super) section: Option<(&'p str, Option<u32>)>,
    pub(super) row: Option<&'p RowKey>,
    pub(super) name: &'p str,
}
