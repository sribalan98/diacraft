//! What the pane keeps between frames.

use std::sync::Arc;

use super::{Checked, Key};

/// What the pane keeps between frames.
#[derive(Default)]
pub(crate) struct AccessState {
    pub(super) checked: Option<Arc<Checked>>,
    /// The finding selected.
    pub(super) selected: Option<Key>,
    /// How many times the check has run: the window state and the tests count them.
    pub(super) checks: u64,
    /// The pane was drawn in this frame (for the window state).
    pub(super) shown: bool,
    /// Recheck was pressed: the next frame checks whatever the drawing is.
    pub(super) force: bool,
    /// A finding was just selected: the pane scrolls to its details and its fix, so that they are in view whatever the list's length.
    pub(super) reveal: bool,
}

impl AccessState {
    /// A new frame: the pane has not been drawn in it yet.
    pub(crate) fn next_frame(&mut self) {
        self.shown = false;
    }
}
