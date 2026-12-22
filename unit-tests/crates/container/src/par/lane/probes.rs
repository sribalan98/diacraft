//! Reads of the lane's workers that only a test asks for.

use super::Lane;

impl<'scope, T: Send + 'scope> Lane<'scope, '_, T> {
    /// How many workers were started.
    pub(in crate::par) fn started(&self) -> usize {
        self.shared.lock().workers.started
    }
}
