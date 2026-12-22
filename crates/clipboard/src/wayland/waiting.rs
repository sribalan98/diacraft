//! Says a call has ended when it is let go, a panic's unwinding included.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

/// Says a call has ended when it is let go, a panic's unwinding included.
pub(super) struct Waiting(pub(super) Arc<AtomicBool>);

impl Drop for Waiting {
    fn drop(&mut self) {
        self.0.store(false, Ordering::SeqCst);
    }
}
