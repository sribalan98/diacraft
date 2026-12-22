//! What the import of an employee file shows the tests, behind the `test-support` feature.

use super::Import;

impl Import {
    /// Whether the import waits for the file chooser of its employee file.
    pub(crate) fn choosing_file(&self) -> bool {
        self.pending.is_some()
    }
}
