//! What DiaCraft's data keeps of the connections of a drawing.

use std::collections::HashMap;

use super::KeptRow;

/// The rows DiaCraft's data keeps, by the `ID` of the page, each page's in the order of its rows.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct KeptGlue {
    pages: HashMap<u32, Vec<KeptRow>>,
}

impl KeptGlue {
    pub(super) fn put(&mut self, page: u32, rows: Vec<KeptRow>) {
        if !rows.is_empty() {
            self.pages.insert(page, rows);
        }
    }

    /// The rows kept of the page whose `ID` is `page`.
    pub(crate) fn of(&self, page: u32) -> &[KeptRow] {
        self.pages.get(&page).map_or(&[], Vec::as_slice)
    }

    /// The `ID`s that the rows kept of a page name, both shapes of each: the file writes them on the shapes, so that the rows name the same shapes when it is read.
    pub(crate) fn named(&self, page: u32) -> impl Iterator<Item = u32> {
        self.of(page).iter().flat_map(|kept| [kept.row.from_sheet, kept.row.to_sheet])
    }
}
