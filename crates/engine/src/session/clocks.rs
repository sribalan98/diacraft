//! The session's clock for the time a save writes into a file.

use super::Session;

impl Session {
    /// Pins the clock every save reads the time from to `now`, in seconds since 1970 (`None` leaves the system's clock to be read again). The VSDX writer's modified time comes from the
    /// caller, so a test that compares two saves byte for byte pins it (NP12).
    pub fn pin_clock(&mut self, now: Option<i64>) {
        self.clock = now;
    }

    /// The time a save writes into a file that has one: the pinned clock's ([`Session::pin_clock`]), else the system's, in seconds since 1970. `None` if the system's clock is before 1970 or too
    /// far on.
    pub fn now(&self) -> Option<i64> {
        self.clock.or_else(|| {
            let elapsed = web_time::SystemTime::now().duration_since(web_time::UNIX_EPOCH).ok()?;
            i64::try_from(elapsed.as_secs()).ok()
        })
    }
}
