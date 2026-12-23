//! A history of a chosen number of steps, for the tests.

use super::History;

impl History {
    /// A history that keeps `limit` steps, or [`History::MIN_STEPS`] when that is more, and [`History::DEFAULT_BYTES`] of them.
    pub fn with_limit(limit: usize) -> Self {
        History::with_limits(limit, History::DEFAULT_BYTES)
    }
}
