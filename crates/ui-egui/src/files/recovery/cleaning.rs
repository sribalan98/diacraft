//! The removals that run on threads of their own, counted: a window that closes waits for those it began.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use super::{Deadline, Running};

/// The removals that run on threads of their own, counted: a window that closes waits for those it began.
#[derive(Default)]
pub(super) struct Cleaning(Arc<AtomicUsize>);

impl Cleaning {
    pub(super) fn spawn(&self, work: impl FnOnce() -> std::io::Result<()> + Send + 'static) {
        self.0.fetch_add(1, Ordering::AcqRel);
        let running = Running(Arc::clone(&self.0));
        // The marker is already durable. A later startup can clean up if this job is interrupted.
        if let Err(why) = std::thread::Builder::new().name("diacraft-recovery-cleanup".to_owned()).spawn(move || {
            let _running = running;
            if let Err(why) = work() {
                log::warn!("recovery cleanup deferred: {why}");
            }
        }) {
            log::warn!("recovery cleanup worker could not start: {why}");
        }
    }

    /// Waits until no removal runs, or until `until`: whether none runs.
    pub(super) fn wait(&self, until: Deadline) -> bool {
        while self.0.load(Ordering::Acquire) > 0 {
            if !until.pause() {
                return false;
            }
        }
        true
    }
}
