//! Where the control transport reads the time.

use std::sync::Arc;
use std::time::Instant;

/// Where the transport reads the time for its deadlines. The shipped server reads [`Instant::now`] ([`Default`]); the tests step a clock of their own.
#[derive(Clone)]
pub struct Clock(Arc<dyn Fn() -> Instant + Send + Sync>);

impl Clock {
    /// A clock that reads the time with `read`.
    pub fn new(read: impl Fn() -> Instant + Send + Sync + 'static) -> Clock {
        Clock(Arc::new(read))
    }

    /// The time now.
    pub(super) fn now(&self) -> Instant {
        (self.0)()
    }
}

impl Default for Clock {
    fn default() -> Clock {
        Clock::new(Instant::now)
    }
}
