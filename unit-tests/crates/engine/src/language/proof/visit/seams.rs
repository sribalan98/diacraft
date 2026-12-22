//! Where the dictionaries a person adds go, chosen by the tests.

use super::Proofing;

impl Proofing {
    /// Chooses between a folder and the page for the dictionaries a person adds. A browser has no folder; a test of the browser's way sets it on a desktop.
    pub(crate) fn set_dictionaries_last_a_visit(&mut self, on: bool) {
        self.visit.on = on;
    }
}
