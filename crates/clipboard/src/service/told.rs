//! Says a request is answered when it is let go, an answer or none.

use std::panic::{AssertUnwindSafe, catch_unwind};

/// Says a request is answered when it is let go, an answer or none.
pub(super) struct Told(pub(super) Option<Box<dyn FnOnce() + Send>>);

impl Drop for Told {
    fn drop(&mut self) {
        if let Some(done) = self.0.take() {
            // A caller's word that panics is the caller's.
            let _ = catch_unwind(AssertUnwindSafe(done));
        }
    }
}
