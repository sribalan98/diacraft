//! What the reads of data files show the tests, behind the `test-support` feature.

use super::DataReads;

impl DataReads {
    /// Whether a file is being read, or a read that somebody waits for has still to begin.
    pub(crate) fn busy(&self) -> bool {
        self.running.iter().any(|read| read.going.strong_count() > 0) || self.waiting.iter().any(|read| read.wanted.strong_count() > 0)
    }
}
