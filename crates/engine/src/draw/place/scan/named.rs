//! The shapes a command names, found in **one walk of the page** ([`find_named`]) and then taken one at a time in the caller's order: a loop that asks `require_shape` for each `ID` walks the page from its top for each (4,096 names on a page of 30,000 shapes would be 58 million visits).

use std::collections::{HashMap, HashSet};

use diacraft_doc::{Document, ShapeRef};

use super::find_named;
use crate::draw::Problem;

/// The shapes a command names, found in **one walk of the page** ([`find_named`]) and then taken one at a time in the caller's order: a loop that asks
/// `require_shape` for each `ID` walks the page from its top for each (4,096 names on a page of 30,000 shapes would be 58 million visits). [`Named::require`] refuses a shape
/// that is not on the page in `require_shape`'s words, so the loop refuses the same `ID`, the first one named that is missing; a page that is not there is refused
/// by [`Named::of`] in the same words too, and for no `ID` nothing is walked and the page is not looked for, as no search is made.
pub(crate) struct Named {
    pub(super) page: u32,
    pub(super) found: HashMap<u32, ShapeRef>,
}

impl Named {
    /// The shapes with `ids` on page `page`, in one walk of it.
    pub(crate) fn of(doc: &Document, page: u32, ids: impl IntoIterator<Item = u32>) -> Result<Named, Problem> {
        let wanted: HashSet<u32> = ids.into_iter().collect();
        Ok(Named { page, found: find_named(doc, page, &wanted)? })
    }

    /// Where the shape with `id` is (the first in document order, as `Document::find_shape` gives it), if it is on the page.
    pub(crate) fn get(&self, id: u32) -> Option<&ShapeRef> {
        self.found.get(&id)
    }

    /// Where the shape with `id` is, or why there is none, in the words of `require_shape`.
    pub(crate) fn require(&self, id: u32) -> Result<ShapeRef, Problem> {
        self.found.get(&id).cloned().ok_or_else(|| Problem::bad(format!("page {} has no shape {id}", self.page)))
    }
}
