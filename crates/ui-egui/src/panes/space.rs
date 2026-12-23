//! A space of the dock: one pane, or several that share it with tabs along the bottom.

use super::Pane;

/// A space of the dock: one pane, or several that share it with tabs along the bottom.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Space {
    pub panes: Vec<Pane>,
    /// The tab on top.
    pub active: usize,
}

impl Space {
    pub(super) fn on_top(&self) -> Option<Pane> {
        self.panes.get(self.active).copied()
    }
}
