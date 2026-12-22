//! Whether the font scan is going, as the tests read it, behind the `test-support` feature.

use super::FontList;

impl FontList {
    /// Whether a scan was started and has not answered yet.
    pub fn scanning(&self) -> bool {
        self.waiting.is_some()
    }
}
