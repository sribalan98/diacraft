//! What the Data Selector shows the tests, behind the `test-support` feature.

use super::Selector;

impl Selector {
    /// Whether a chooser is open.
    pub(crate) fn choosing(&self) -> bool {
        self.file.choosing()
    }
}
