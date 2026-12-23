//! What is left of the budget of one search.

use super::{MAX_SEARCHED_BYTES, Stop};

/// The most masters one search looks at, over all the stencils.
pub const MAX_SEARCHED_MASTERS: usize = 100_000;

/// What is left of the budget of one search.
pub(super) struct Budget {
    pub(super) masters: usize,
    pub(super) bytes: usize,
    pub(super) stop: Option<Stop>,
}

impl Budget {
    pub(super) fn new() -> Budget {
        Budget { masters: MAX_SEARCHED_MASTERS, bytes: MAX_SEARCHED_BYTES, stop: None }
    }

    /// Takes the room for one master that is read from `bytes` bytes of text → whether there was room. A refusal is remembered and every later one is the same, so a search
    /// that is out of room reads nothing more.
    pub(super) fn charge(&mut self, bytes: usize) -> bool {
        if self.stop.is_some() {
            return false;
        }
        if self.masters == 0 {
            self.stop = Some(Stop::Masters);
            return false;
        }
        if bytes > self.bytes {
            self.stop = Some(Stop::Bytes);
            return false;
        }
        self.masters -= 1;
        self.bytes -= bytes;
        true
    }
}
