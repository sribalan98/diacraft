//! The window's test clocks, behind the `test-support` feature: one that stands still until the test advances it, and one that goes the same step
//! further each time it is read. The application's clock is the machine's ([`Clock::real`]).

use std::sync::{Arc, Mutex, PoisonError, Weak};
use std::time::Duration;

use super::Clock;

/// The manual clocks made, each with the time a test has let pass on it: how [`Clock::advance`] finds a clock's own time, and how
/// [`Clock::is_manual`] tells a test's clock from the others. An entry goes once its clock and every clone of it are gone.
static MANUAL: Mutex<Vec<(Weak<Read>, Passed)>> = Mutex::new(Vec::new());

/// What a clock reads the time with.
type Read = dyn Fn() -> Duration + Send + Sync;

/// The time a test has let pass on a manual clock.
type Passed = Arc<Mutex<Duration>>;

impl Clock {
    /// A clock that stays where it is until [`Clock::advance`] moves it.
    pub fn manual() -> Clock {
        let passed = Arc::new(Mutex::new(Duration::ZERO));
        let held = Arc::clone(&passed);
        let read: Arc<Read> = Arc::new(move || *held.lock().unwrap_or_else(PoisonError::into_inner));
        let mut manual = MANUAL.lock().unwrap_or_else(PoisonError::into_inner);
        manual.retain(|(clock, _)| clock.strong_count() > 0);
        manual.push((Arc::downgrade(&read), passed));
        Clock(read)
    }

    /// A clock that goes `step` further each time it is read, to see what a slow machine does to the window: the window reads it once a frame, so every
    /// frame takes `step` more of the window's time, and a timer of 150 ms runs out after a few frames **on any machine, every time**. For the tests' hook
    /// (`DIACRAFT_TEST_CLOCK=tick:60`), never for the application.
    pub fn ticking(step: Duration) -> Clock {
        let passed = Mutex::new(Duration::ZERO);
        Clock::new(move || {
            let mut passed = passed.lock().unwrap_or_else(PoisonError::into_inner);
            *passed = passed.saturating_add(step);
            *passed
        })
    }

    /// Lets `by` pass on a manual clock. The machine's clock goes by itself: this does nothing to it, nor to a ticking one.
    pub fn advance(&self, by: Duration) {
        if let Some(passed) = self.passed() {
            let mut passed = passed.lock().unwrap_or_else(PoisonError::into_inner);
            *passed = passed.saturating_add(by);
        }
    }

    /// Whether the clock is a test's.
    pub fn is_manual(&self) -> bool {
        self.passed().is_some()
    }

    /// The time let pass on this clock, if it is a manual one.
    fn passed(&self) -> Option<Passed> {
        let this = Arc::downgrade(&self.0);
        let manual = MANUAL.lock().unwrap_or_else(PoisonError::into_inner);
        manual.iter().find(|(clock, _)| Weak::ptr_eq(clock, &this)).map(|(_, passed)| Arc::clone(passed))
    }
}
