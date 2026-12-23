//! What recovery shows the tests, behind the `test-support` feature.

use crate::app::DiacraftApp;

impl DiacraftApp {
    /// Whether the recovery worker has an answer still to give (a scan, a copy being written, read or discarded). For tests and agents.
    pub fn recovery_working(&self) -> bool {
        self.recovery.worker.is_some()
    }
}
