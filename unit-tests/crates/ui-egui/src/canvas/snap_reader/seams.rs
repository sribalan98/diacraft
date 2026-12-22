//! The snap reader as the tests make and read it, behind the `test-support` feature: a reader held by a hook, and whether a request waits.

use super::{Hook, SnapReader};

impl SnapReader {
    /// A threaded reader whose thread calls `hook` before each request it works on: a test holds the work back with it, and counts it.
    pub fn threaded_with(hook: Hook) -> SnapReader {
        SnapReader { hook: Some(hook), ..SnapReader::threaded() }
    }

    /// Whether a request is waiting for its answer.
    pub fn busy(&self) -> bool {
        !self.pending.is_empty()
    }
}
