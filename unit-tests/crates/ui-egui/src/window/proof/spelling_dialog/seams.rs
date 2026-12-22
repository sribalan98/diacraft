//! The word the Spelling window is at and its Change to text, as the tests read them, behind the `test-support` feature.

use crate::app::DiacraftApp;

impl DiacraftApp {
    /// The word the Spelling window is at. For tests and agents.
    pub fn spelling_dialog_word(&self) -> Option<&str> {
        self.ui.proof.spelling.as_ref().and_then(|d| d.stop()).map(|s| s.word.as_str())
    }

    /// The text of the window's Change to box. For tests and agents.
    pub fn spelling_dialog_change_to(&self) -> Option<&str> {
        self.ui.proof.spelling.as_ref().map(|d| d.change_to.as_str())
    }
}
