//! The worker publishes a short status and advertises Stop only during an interruptible phase.

use std::sync::{
    Mutex,
    atomic::{AtomicBool, Ordering},
};

/// The worker publishes a short status and advertises Stop only during an interruptible
/// phase. Stop asks the builder to return its partial result. Cancel discards the operation.
#[derive(Default)]
pub struct Progress {
    cancelled: AtomicBool,
    stop: AtomicBool,
    display: Mutex<(String, bool)>,
}

impl Progress {
    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::Release);
    }
    pub fn cancelled(&self) -> bool {
        self.cancelled.load(Ordering::Acquire)
    }
    pub fn stop_requested(&self) -> bool {
        self.stop.load(Ordering::Acquire)
    }

    pub fn request_stop(&self) {
        let display = self.display.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        if display.1 {
            self.stop.store(true, Ordering::Release);
        }
    }

    /// For a feature worker. Only bounded display text crosses to the window.
    pub fn report(&self, message: &str, can_stop: bool) {
        *self.display.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = (crate::shown(message, 160), can_stop);
    }

    pub fn status(&self) -> (String, bool) {
        self.display.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone()
    }
}
