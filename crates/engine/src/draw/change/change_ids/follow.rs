//! What the changed shapes of page `page` are named by after [`renumber`](crate::draw::change::change_ids::renumber), for a formula read before it and written after it.

use std::collections::HashMap;

use diacraft_doc::{Cell, FormulaSlot, ShapeRef};

use super::{PageNames, Reached, followed};

/// What the changed shapes of page `page` are named by after [`renumber`](crate::draw::change::change_ids::renumber), for a formula read before it and written after it.
pub(in crate::draw) struct Follow {
    pub(super) page: u32,
    pub(super) map: HashMap<u32, u32>,
    pub(super) names: PageNames,
    pub(super) reached: Reached,
}

impl Follow {
    /// Makes the formula of a cell of the shape at `at` that was read before the change name the changed shapes by their new `ID`s and names.
    pub(in crate::draw) fn cell(&self, at: &ShapeRef, cell: &mut Cell) {
        let FormulaSlot::Local(formula) = &cell.formula else { return };
        let peers = at.path.split_last().and_then(|(_, parent)| self.reached.get(parent));
        if let Some(source) = followed(&formula.source, self.page, &self.map, &self.names, peers, self.reached.get(&Vec::new())) {
            cell.formula = Cell::with_formula(&source, None).formula;
        }
    }
}
