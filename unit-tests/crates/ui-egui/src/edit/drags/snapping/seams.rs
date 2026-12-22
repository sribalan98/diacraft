//! Whether the reader has a page to make ready, as the tests read it, behind the `test-support` feature.

use crate::app::DiacraftApp;

impl DiacraftApp {
    /// Whether the reader has a page to make ready that it has not finished with: the window is not yet at rest.
    pub fn snap_reading(&self) -> bool {
        self.ui.edit.reader.busy()
    }
}
