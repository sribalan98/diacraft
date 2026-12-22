//! The group a drag under way would join, as the tests read it, behind the `test-support` feature.

use crate::app::DiacraftApp;

impl DiacraftApp {
    /// The group that the shapes of the drag under way would join if the button came up now, for the tests: the one wearing the mark. `None` with no drag, or none over a group that
    /// takes the shapes.
    pub fn drop_group(&self) -> Option<u32> {
        self.ui.edit.gesture.as_ref().filter(|g| g.active).and_then(|g| g.landing.group)
    }
}
