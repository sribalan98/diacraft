//! What the window remembers of AutoConnect: the shape the pointer rests on and the flyout open.

use egui::Pos2;

use super::{Flyout, Hover};

/// What the window remembers of AutoConnect: the shape the pointer rests on and the flyout open.
#[derive(Default)]
pub(crate) struct AutoState {
    pub(super) hover: Option<Hover>,
    pub(super) flyout: Option<Flyout>,
    /// Where the pointer was in the last frame, over the drawing area.
    pub(super) pointer: Option<Pos2>,
}

impl AutoState {
    /// Closes the flyout, if one is open. → whether there was one.
    pub(crate) fn close_flyout(&mut self) -> bool {
        self.flyout.take().is_some()
    }

    /// Whether a flyout is open.
    pub(crate) fn has_flyout(&self) -> bool {
        self.flyout.as_ref().is_some_and(|f| f.open)
    }
}
