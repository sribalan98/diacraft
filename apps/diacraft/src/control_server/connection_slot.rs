//! One of the [`MAX_CONNECTIONS`](crate::control_server::MAX_CONNECTIONS) places; returned when dropped.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

/// One of the [`MAX_CONNECTIONS`](crate::control_server::MAX_CONNECTIONS) places; returned when dropped.
pub(super) struct ConnectionSlot(pub(super) Arc<AtomicUsize>);

impl Drop for ConnectionSlot {
    fn drop(&mut self) {
        // Each acquisition makes exactly one slot, which cannot be cloned.
        self.0.fetch_sub(1, Ordering::SeqCst);
    }
}
