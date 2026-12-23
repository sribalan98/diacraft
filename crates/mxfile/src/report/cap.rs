//! A budget: `charge` keeps what fits and refuses what does not.

/// A budget: `charge` keeps what fits and refuses what does not. It never wraps, once it has refused it refuses everything after (even a charge of nothing), and the sum it
/// keeps never passes the cap. Small enough to prove.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Cap {
    used: u64,
    max: u64,
    refused: bool,
}

impl Cap {
    pub(crate) fn new(max: u64) -> Cap {
        Cap { used: 0, max, refused: false }
    }

    /// Keeps `n` more and says `true`, when the sum stays within the cap; else keeps nothing and says `false`, now and for every charge after.
    pub(crate) fn charge(&mut self, n: u64) -> bool {
        if self.refused {
            return false;
        }
        match self.used.checked_add(n) {
            Some(sum) if sum <= self.max => {
                self.used = sum;
                true
            }
            _ => {
                self.refused = true;
                false
            }
        }
    }

    /// What fits still, which is nothing once the cap has refused.
    pub(crate) fn left(&self) -> u64 {
        if self.refused { 0 } else { self.max.saturating_sub(self.used) }
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/mxfile/src/report/cap/tests.rs"]
mod tests;
