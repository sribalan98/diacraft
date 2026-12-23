//! The parts of one page: its enclosures and the others, each list in the page's order.

use super::{Grid, Part};

/// The parts of one page: its enclosures and the others, each list in the page's order.
#[derive(Clone, Debug, Default)]
pub(in crate::solutions::panel) struct PageParts {
    pub grids: Vec<Grid>,
    pub parts: Vec<Part>,
}

impl PageParts {
    pub(in crate::solutions::panel) fn grid(&self, id: u32) -> Option<&Grid> {
        self.grids.iter().find(|g| g.id == id)
    }
}
