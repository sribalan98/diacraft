//! A budget of steps for one search: charged before the work is done.

use super::Refused;

/// A budget of steps for one search: charged before the work is done.
#[derive(Debug, Clone)]
pub struct Work {
    used: u64,
    limit: u64,
    /// How many sections of rows the search left unread because a shape had more rows than it reads: told in the answer, never dropped silently.
    unread: u64,
}

impl Work {
    /// A budget of `limit` steps.
    pub fn new(limit: u64) -> Work {
        Work { used: 0, limit, unread: 0 }
    }

    /// Takes `steps` off the budget: `Err` when that passes the limit.
    pub fn charge(&mut self, steps: u64) -> Result<(), Refused> {
        self.used = self.used.saturating_add(steps);
        if self.used > self.limit { Err(Refused) } else { Ok(()) }
    }

    /// The steps charged so far.
    pub fn used(&self) -> u64 {
        self.used
    }

    /// Notes a section of rows that was too long to read.
    pub fn note_unread(&mut self) {
        self.unread = self.unread.saturating_add(1);
    }

    /// How many sections of rows were left unread.
    pub fn unread(&self) -> u64 {
        self.unread
    }

    /// The limit.
    pub fn limit(&self) -> u64 {
        self.limit
    }
}
