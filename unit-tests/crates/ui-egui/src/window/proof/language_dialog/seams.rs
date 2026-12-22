//! The tag the Language window marks, as the tests read it, behind the `test-support` feature.

use crate::app::DiacraftApp;

impl DiacraftApp {
    /// The tag the window marks. For tests and agents.
    pub fn language_dialog_chosen(&self) -> Option<&str> {
        self.ui.proof.language_dialog.as_ref().and_then(|d| d.chosen.as_deref())
    }
}
