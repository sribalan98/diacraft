//! The memory of one commit, which its passes share: what a pass wrote, and the document holds, is not there for the next.

use std::collections::HashMap;

use diacraft_doc::{CellAddr, SheetRef};

/// The byte budget of one commit and how much of it the values its passes wrote take, each charged as a write not yet made is. A pass starts with what is left.
pub(crate) struct CommitMemory {
    budget: u64,
    held: u64,
    /// Whether each cell is told apart, so that one that is written again is charged for the value it holds and not for each it held. Only a commit that goes on to more
    /// passes needs it.
    by_cell: bool,
    cells: HashMap<(SheetRef, CellAddr), u64>,
}

impl CommitMemory {
    pub(crate) fn new(budget: u64) -> CommitMemory {
        CommitMemory { budget, held: 0, by_cell: false, cells: HashMap::new() }
    }

    /// What is left for a pass.
    pub(crate) fn left(&self) -> u64 {
        self.budget.saturating_sub(self.held)
    }

    /// From now on each cell is told apart.
    pub(crate) fn tell_cells_apart(&mut self) {
        self.by_cell = true;
    }

    /// Charges the value of `bytes` a pass writes to `addr` of `sheet`.
    pub(crate) fn wrote(&mut self, sheet: &SheetRef, addr: &CellAddr, bytes: u64) {
        if self.by_cell
            && let Some(before) = self.cells.insert((sheet.clone(), addr.clone()), bytes)
        {
            self.held = self.held.saturating_sub(before);
        }
        self.held = self.held.saturating_add(bytes);
    }
}
