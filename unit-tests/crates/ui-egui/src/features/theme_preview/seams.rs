//! The gate a test puts before the theme preview's worker, behind the `test-support` feature.

use std::sync::Arc;

use crate::canvas::preview_worker::PreviewHold;

use super::ThemePreview;

impl ThemePreview {
    /// Makes the copies on the calling thread, at once.
    pub(crate) fn make_inline(&mut self) {
        self.inline = true;
        self.worker = None;
        self.pending = None;
    }

    /// Makes the copies on a thread of their own that waits for `hold` to open before it makes one.
    pub(crate) fn set_hold(&mut self, hold: Arc<PreviewHold>) {
        self.inline = false;
        self.worker = None;
        self.pending = None;
        self.hold = Some(hold);
    }
}
