//! What Quick Import shows the tests, behind the `test-support` feature.

use super::Quick;
use super::Stage;

impl Quick {
    /// Whether a chooser is open or the phases are running.
    pub(crate) fn working(&self) -> bool {
        self.file.choosing() || self.stage == Stage::Running
    }
}
