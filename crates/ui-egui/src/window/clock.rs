//! The window's clock: the one place the window's own logic reads the time.
//!
//! Some of the window's work waits for time to pass: a still view is drawn again in full after [`crate::canvas::picture::REST_AFTER`], a
//! drawing that failed is not asked for again for a second, a finished edit's outline is kept for a second and a half, the progress card counts
//! seconds, and the control channel's quit delay and screenshot timeout run out. Read from the machine's clock, those would make a test's frames
//! depend on how fast the machine is. So the window takes a [`Clock`], shared by every clone: the machine's for the application
//! ([`Clock::real`]), and in a test one that stands still until the test advances it (`docs/testing.md`, "The window's clock"). Real time on
//! purpose stays outside it: the render worker's own limits, and the timed repaints that wake the window.

use std::fmt;
use std::sync::Arc;
use std::time::Duration;

use web_time::Instant;

/// A source of time: how long since it began, as the function it was made with reads it. Cloned, it is the same clock.
#[derive(Clone)]
pub struct Clock(Arc<dyn Fn() -> Duration + Send + Sync>);

impl Clock {
    /// A clock that reads the time with `read`: how long since the clock began.
    pub(crate) fn new(read: impl Fn() -> Duration + Send + Sync + 'static) -> Clock {
        Clock(Arc::new(read))
    }

    /// The machine's clock, from the moment the clock was made.
    pub fn real() -> Clock {
        let began = Instant::now();
        Clock::new(move || began.elapsed())
    }

    /// How long since the clock began.
    pub fn now(&self) -> Duration {
        (self.0)()
    }
}

impl Default for Clock {
    fn default() -> Clock {
        Clock::real()
    }
}

impl fmt::Debug for Clock {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_tuple("Clock").finish_non_exhaustive()
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/window/clock/tests.rs"]
mod tests;

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../../unit-tests/crates/ui-egui/src/window/clock/seams.rs"]
mod seams;
