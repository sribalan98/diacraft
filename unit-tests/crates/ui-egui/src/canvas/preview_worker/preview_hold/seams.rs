//! The preview worker's gate as a test uses it, behind the `test-support` feature: one made closed, and opened and closed again.

use std::sync::{Arc, Condvar, Mutex, PoisonError};

use super::PreviewHold;

impl PreviewHold {
    /// A gate that is closed.
    pub fn closed() -> Arc<PreviewHold> {
        Arc::new(PreviewHold { closed: Mutex::new(true), opened: Condvar::new() })
    }

    /// Lets the jobs the thread holds, and the ones that come, be run.
    pub fn open(&self) {
        *self.closed.lock().unwrap_or_else(PoisonError::into_inner) = false;
        self.opened.notify_all();
    }

    /// Holds the jobs that come.
    pub fn close(&self) {
        *self.closed.lock().unwrap_or_else(PoisonError::into_inner) = true;
    }
}
