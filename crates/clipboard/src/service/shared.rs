//! What the caller's side and the thread share.

use std::sync::atomic::AtomicU64;
use std::sync::{Mutex, PoisonError};

use crate::Waker;

/// What the caller's side and the thread share.
#[derive(Default)]
pub(super) struct Shared {
    /// The number of the last request answered or given up by the thread.
    pub(super) done: AtomicU64,
    /// What wakes the client while it serves.
    pub(super) waker: Mutex<Option<Waker>>,
}

impl Shared {
    pub(super) fn wake(&self) {
        let waker = self.waker.lock().unwrap_or_else(PoisonError::into_inner).clone();
        if let Some(wake) = waker {
            wake();
        }
    }

    pub(super) fn set_waker(&self, waker: Option<Waker>) {
        *self.waker.lock().unwrap_or_else(PoisonError::into_inner) = waker;
    }
}
