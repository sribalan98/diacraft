//! A time limit on the machine's own clock, for a wait on the thread of a window that is closing: no frame runs then, so the window's clock does not move.

use std::time::{Duration, Instant};

/// How soon a lock that is waited for within a limit is tried again.
const POLL: Duration = Duration::from_millis(10);

/// A time limit on the machine's own clock, for a wait on the thread of a window that is closing: no frame runs then, so the window's clock does not move. This
/// file is the one that reads the machine's time for it.
#[derive(Clone, Copy)]
pub(in crate::files::recovery) struct Deadline(Instant);

impl Deadline {
    /// The limit `wait` from now (now, if that time cannot be told).
    pub(in crate::files::recovery) fn after(wait: Duration) -> Deadline {
        let now = Instant::now();
        Deadline(now.checked_add(wait).unwrap_or(now))
    }

    /// The time left, none once the limit has passed.
    pub(in crate::files::recovery) fn left(self) -> Duration {
        self.0.saturating_duration_since(Instant::now())
    }

    /// Waits a step of at most [`POLL`] on the way to the limit: whether there was time left to wait. The loop that waits with it ends when the time is out.
    pub(in crate::files::recovery) fn pause(self) -> bool {
        let left = self.left();
        if left.is_zero() {
            return false;
        }
        std::thread::sleep(left.min(POLL));
        true
    }
}
