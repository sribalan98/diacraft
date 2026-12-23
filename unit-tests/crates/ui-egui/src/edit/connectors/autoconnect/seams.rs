//! What the AutoConnect flyout shows, the preview of the master under the pointer, and the shape a drag from an arrow would join, as the tests
//! read them, behind the `test-support` feature.

use crate::app::DiacraftApp;

impl DiacraftApp {
    /// The side and the names of the masters of the flyout that is open, for tests and agents.
    pub fn autoconnect_flyout(&self) -> Option<(String, Vec<String>)> {
        self.ui.edit.auto.flyout.as_ref().filter(|f| f.open).map(|f| (f.side.word().to_owned(), f.masters.iter().map(|m| m.name.clone()).collect()))
    }

    /// The master of the open flyout that has the pointer or the keyboard (its place in the flyout, from 0).
    pub fn autoconnect_current(&self) -> Option<usize> {
        self.ui.edit.auto.flyout.as_ref().filter(|f| f.open).and_then(|f| f.current)
    }

    /// Where the preview of the master under the pointer is, in paper inches: the middle of the shape the arrow would make.
    pub fn autoconnect_ghost(&self) -> Option<(f64, f64)> {
        self.ui.edit.auto.flyout.as_ref().filter(|f| f.open && f.current.is_some()).and_then(|f| f.ghost.as_ref()).map(|g| g.centre)
    }

    /// How big the preview of the master under the pointer is, in paper inches: the size of the shape the arrow would make.
    pub fn autoconnect_ghost_size(&self) -> Option<(f64, f64)> {
        self.ui.edit.auto.flyout.as_ref().filter(|f| f.open && f.current.is_some()).and_then(|f| f.ghost.as_ref()).map(|g| g.size)
    }

    /// The shape a drag from an arrow would join if the button came up now.
    pub fn autoconnect_drag_target(&self) -> Option<u32> {
        let g = self.ui.edit.gesture.as_ref().filter(|g| g.active)?;
        match (&g.mode, g.target) {
            (
                crate::edit::drags::gesture::Mode::Arrow { from, .. },
                crate::edit::drags::gesture::Target::Point { id, .. } | crate::edit::drags::gesture::Target::Shape(id),
            ) if id != *from => Some(id),
            _ => None,
        }
    }
}
