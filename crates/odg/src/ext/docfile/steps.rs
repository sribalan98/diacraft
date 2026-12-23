//! The steps a walk of the model for the document file may still take: charged **before** the work is done, and held to what the save's step cap has left, so that a walk stops at the cap and does not run on to the end of a hostile model (the cap is consulted by the caller, which refuses the save when [`Steps::over`]).

/// The steps a walk of the model for the document file may still take: charged **before** the work is done, and held to what the save's step cap has left, so that a
/// walk stops at the cap and does not run on to the end of a hostile model (the cap is consulted by the caller, which refuses the save when [`Steps::over`]).
pub(crate) struct Steps {
    room: u64,
    left: u64,
    over: bool,
}

impl Steps {
    /// A count with `room` steps to take.
    pub(crate) fn new(room: u64) -> Steps {
        Steps { room, left: room, over: false }
    }

    /// Takes `n` steps, charged before the work: `false` when they are more than are left, and from then on (the walk stops).
    pub(crate) fn take(&mut self, n: u64) -> bool {
        if self.over || n > self.left {
            self.over = true;
            self.left = 0;
            return false;
        }
        self.left -= n;
        true
    }

    /// The steps left (none, once over): what a walk that charges after it looks may count to.
    pub(crate) fn left(&self) -> u64 {
        self.left
    }

    /// The steps taken (all the room, once over).
    pub(crate) fn used(&self) -> u64 {
        self.room - self.left
    }

    /// Whether a walk asked for more than the room.
    pub(crate) fn over(&self) -> bool {
        self.over
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/ext/docfile/steps/tests.rs"]
mod tests;
