//! One removal that runs: it counts itself out when its thread ends, or when the thread could not start.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

/// One removal that runs: it counts itself out when its thread ends, or when the thread could not start.
pub(super) struct Running(pub(super) Arc<AtomicUsize>);

impl Drop for Running {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::AcqRel);
    }
}
