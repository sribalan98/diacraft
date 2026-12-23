//! What the pane tests ask that needs nothing private to a pane file: the panes' layout, the branches of Drawing Explorer that are open and the fields held in an edit.

use crate::app::DiacraftApp;
use crate::panes::Branch;

impl DiacraftApp {
    /// The panes open, a list of the panes of each space from the top down: what the window state says.
    pub fn pane_layout(&self) -> Vec<Vec<&'static str>> {
        self.ui.panes.layout()
    }

    /// Whether a branch of Drawing Explorer is unfolded. For tests and the window state.
    pub fn explorer_branch_open(&self, branch: Branch) -> bool {
        self.ui.panes.explorer.is_open(branch)
    }

    /// How many fields are held in an edit: one has the focus, or has lost it and not been finished. For tests.
    pub fn pane_edits_open(&self) -> usize {
        self.ui.panes.fields.open_edits()
    }
}
