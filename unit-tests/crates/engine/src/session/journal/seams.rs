//! Journal seams that the tests call: how many entries the journal holds in memory.

use super::Journal;

impl Journal {
    /// How many entries are held in memory: [`Journal::entries`] shows at most the limit of them.
    pub fn held_len(&self) -> usize {
        self.entries.len()
    }
}
