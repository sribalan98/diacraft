//! Stops a job before it reaches the spooler, from any thread.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

/// Stops a job before it reaches the spooler, from any thread.
#[derive(Default)]
pub struct PrintCancel {
    cancelled: AtomicBool,
    hook: Mutex<Option<Box<dyn FnOnce() + Send>>>,
}

impl PrintCancel {
    pub fn new() -> PrintCancel {
        PrintCancel::default()
    }

    /// Asks for the job to stop. The service's hook, if it set one, runs now (once).
    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::SeqCst);
        let hook = self.hook.lock().ok().and_then(|mut h| h.take());
        if let Some(hook) = hook {
            hook();
        }
    }

    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(Ordering::SeqCst)
    }

    /// For a service: `hook` runs when the job is cancelled, at once if it already was. A spooler that has a cancel of its own calls it here.
    pub fn on_cancel(&self, hook: impl FnOnce() + Send + 'static) {
        if self.is_cancelled() {
            hook();
        } else if let Ok(mut slot) = self.hook.lock() {
            *slot = Some(Box::new(hook));
            // Cancelled between the check and the lock: nobody else will run it.
            if self.is_cancelled()
                && let Some(hook) = slot.take()
            {
                drop(slot);
                hook();
            }
        }
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/backstage/print/print_cancel/tests.rs"]
mod tests;
