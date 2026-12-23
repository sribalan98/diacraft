//! A file the browser holds in memory that a box handed on to another dialog: the page lets it go when the last holder drops it.

use super::Held;

/// A file the browser holds in memory that a box handed on to another dialog: the page lets it go when the last holder drops it.
pub(crate) struct HeldFile(pub(super) Held);

impl std::fmt::Debug for HeldFile {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("HeldFile").field("path", &self.0.1).finish()
    }
}

impl Drop for HeldFile {
    fn drop(&mut self) {
        self.0.0.release(&self.0.1);
    }
}
