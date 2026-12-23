//! What the clipboard crate's tests use that the program does not: whether the time a request was given has passed, a wait of their own at a service's end, and a clock they move by hand.

use std::sync::mpsc::{self, RecvTimeoutError};
use std::time::Duration;

use web_time::Instant;

use crate::{ClipboardError, Opener, Pending, Service};

impl<T> Pending<T> {
    /// Whether the time the request was given has passed since it was started. The request may still run.
    pub fn overdue(&self) -> bool {
        self.deadline.is_some_and(|deadline| Instant::now() >= deadline)
    }
}

impl Service {
    /// A service whose client is made by `open`, on the service's thread, and whose time is read by `clock` in place of the system's. The tests move it by hand.
    pub fn with_clock(open: Opener, clock: impl Fn() -> Instant + Send + 'static) -> Result<Service, ClipboardError> {
        Service::spawn(open, Box::new(clock))
    }

    /// With the wait at the service's end done by `wait` in place of the channel's `recv_timeout`. The tests stand it at its limit.
    pub fn with_end_wait(mut self, wait: impl FnMut(&mpsc::Receiver<()>, Duration) -> Result<(), RecvTimeoutError> + Send + 'static) -> Service {
        self.end_wait = Box::new(wait);
        self
    }
}
