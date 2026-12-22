//! Counts a reading thread while it lives; dropped when the thread ends, however it ends.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

/// Counts a reading thread while it lives; dropped when the thread ends, however it ends.
pub(super) struct Reading(Arc<AtomicUsize>);

impl Reading {
    pub(super) fn begin(count: &Arc<AtomicUsize>) -> Reading {
        count.fetch_add(1, Ordering::SeqCst);
        Reading(Arc::clone(count))
    }
}

impl Drop for Reading {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::SeqCst);
    }
}
