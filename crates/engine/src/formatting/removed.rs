//! The cells a command plans to take out of the sheets of shapes, so that a sheet reads what its master or a style gives there.

use std::collections::HashMap;
use std::collections::hash_map::Entry;

use diacraft_doc::{CellAddr, SheetRef};

/// The cells to be taken out, in the order planned. Each is looked up in a table, so that the cost of a command grows with its cells and not with their
/// square.
#[derive(Default)]
pub(super) struct Removed {
    /// In the order planned. A cell that is written after all leaves its place empty.
    order: Vec<Option<(SheetRef, CellAddr)>>,
    /// Where in `order` each cell to be taken out is.
    places: HashMap<(SheetRef, CellAddr), usize>,
}

impl Removed {
    /// Plans the cell `key` to be taken out. → whether it was not planned already.
    pub(super) fn plan(&mut self, key: (SheetRef, CellAddr)) -> bool {
        crate::tally::core::removals_looked_at(1);
        match self.places.entry(key) {
            Entry::Occupied(_) => false,
            Entry::Vacant(free) => {
                self.order.push(Some(free.key().clone()));
                free.insert(self.order.len() - 1);
                true
            }
        }
    }

    /// The cell `key` is written after all, and is not taken out.
    pub(super) fn keep(&mut self, key: &(SheetRef, CellAddr)) {
        crate::tally::core::removals_looked_at(1);
        if let Some(at) = self.places.remove(key)
            && let Some(slot) = self.order.get_mut(at)
        {
            *slot = None;
        }
    }

    /// Plans the cells of `other` to be taken out too, after those planned here.
    pub(super) fn append(&mut self, other: Removed) {
        for key in other.order.into_iter().flatten() {
            self.plan(key);
        }
    }

    pub(super) fn len(&self) -> usize {
        self.places.len()
    }

    pub(super) fn is_empty(&self) -> bool {
        self.places.is_empty()
    }

    /// The cells, in the order planned.
    pub(super) fn cells(&self) -> impl Iterator<Item = &(SheetRef, CellAddr)> {
        self.order.iter().flatten()
    }

    /// The cells, in the order planned, given away.
    pub(super) fn into_cells(self) -> impl Iterator<Item = (SheetRef, CellAddr)> {
        self.order.into_iter().flatten()
    }
}
