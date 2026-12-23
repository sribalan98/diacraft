//! What the editing languages group tells the tests, behind the `test-support` feature.

use super::EditingDraft;

impl EditingDraft {
    /// The languages shown now.
    pub(crate) fn languages_shown(&self) -> &[String] {
        &self.now
    }
}
