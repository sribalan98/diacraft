//! What the Save page shows the tests, behind the `test-support` feature: its check box and box of minutes.

use super::RecoveryDraft;

impl RecoveryDraft {
    /// The check box and the box as they show now. For tests and agents.
    pub(in crate::backstage::options_dialog) fn shown(&self) -> (bool, String) {
        (self.on, self.minutes.clone())
    }
}
