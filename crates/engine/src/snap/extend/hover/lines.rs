//! The lines of a page, which are no snap targets of their own, and the shapes whose layers hide them or let nothing snap to them.

use std::collections::HashSet;

use diacraft_doc::Document;

use crate::snap::index::ShapeIndex;

/// The lines of a page, which are no snap targets of their own, and the shapes whose layers hide them or let nothing snap to them.
#[derive(Debug)]
pub(in crate::snap) struct Lines {
    pub(super) index: ShapeIndex,
    pub(super) barred: HashSet<u32>,
}

impl Lines {
    pub fn read(doc: &Document, page: u32, k: f64, limit: usize) -> Lines {
        let standing = crate::draw::layers::page_standing(doc, page).unwrap_or_default();
        let barred = standing.iter().filter(|(_, st)| st.no_snap || st.hidden).map(|(id, _)| *id).collect();
        Lines { index: ShapeIndex::of_lines(doc, page, k, limit), barred }
    }

    pub fn held_bytes(&self) -> usize {
        // An `ID` in the table of a set, with the room a table keeps.
        self.index.held_bytes().saturating_add(self.barred.len().saturating_mul(16))
    }
}
