//! The state of one resolution: what has been found, and the warnings met.

use super::{DefaultSpec, Located, Rebind, Resolved, Source, Warnings};
use crate::sheet::cell::Cell;
use crate::sheet::sheet_ref::SheetRef;

/// The state of one resolution: what has been found, and the warnings met.
pub(super) struct Walk<'a> {
    pub(super) default: DefaultSpec,
    pub(super) warnings: Warnings,
    /// The first cell on the way that holds a `V`.
    pub(super) first_value: Option<Located<'a>>,
    /// The cell that ended the search.
    pub(super) stopper: Option<Located<'a>>,
    pub(super) rebind: Option<Rebind>,
    pub(super) listed: bool,
    /// Whether the walk has met a cell at all.
    pub(super) met_a_cell: bool,
}

impl<'a> Walk<'a> {
    /// Notes a cell on the way; true when it ends the search.
    pub(super) fn visit(&mut self, source: Source, cell: &'a Cell) -> bool {
        self.met_a_cell = true;
        if self.first_value.is_none() && cell.value.is_some() {
            self.first_value = Some(Located { source: source.clone(), cell: Some(cell) });
        }
        if cell.ends_search() {
            self.stopper = Some(Located { source, cell: Some(cell) });
            return true;
        }
        false
    }

    /// A row or section deleted (`Del`) at a step after the sheet's own ends the walk (nothing below it is
    /// inherited). What the walk found before it stands (a cell of the sheet's own that holds a `V` has the last word, `Inh` or
    /// not): the answer is what was found, and `None` when it found no cell at all.
    pub(super) fn ended_by_a_deletion(self, on: &SheetRef) -> Option<Resolved<'a>> {
        self.met_a_cell.then(|| self.finish(on.clone()))
    }

    pub(super) fn finish(self, on: SheetRef) -> Resolved<'a> {
        Resolved {
            formula: self.stopper.unwrap_or_else(Located::nowhere),
            value: self.first_value.unwrap_or_else(Located::nowhere),
            on,
            rebind: self.rebind,
            default: self.default,
            listed: self.listed,
            warnings: self.warnings,
        }
    }
}
