//! What the help crate's tests use that the program does not: how many words the index holds.

use crate::index::TopicIndex;

impl TopicIndex {
    /// How many words are indexed.
    pub fn word_count(&self) -> usize {
        self.words
    }
}
