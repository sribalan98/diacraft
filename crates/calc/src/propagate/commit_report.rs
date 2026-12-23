//! What a commit did: the counts that tell the caller what was written, left and cut short.

use crate::eval::EvalStats;

/// What a commit did.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CommitReport {
    /// Cells whose cached value or error was written.
    pub written: u64,
    /// Of those, cells that were not in the file: `F` `Inh` cells added for an inherited result that differs from the source's.
    pub added: u64,
    /// Cells whose result agrees with what they hold.
    pub unchanged: u64,
    /// Cells not written because their result is unknown, has no `V` form, or is not a result (the depth limit).
    pub skipped: u64,
    /// Writes the model refused (a deleted row or section).
    pub refused: u64,
    /// Whether the steps or the memory ran out; what was gathered before is still written.
    pub budget_exhausted: bool,
    pub memory_exhausted: bool,
    pub stats: EvalStats,
    /// Formulas the `SETF` calls the commit reached wrote (`setf.rs`): each a cell write of origin `Setf`, whose cell and readers were worked out again.
    pub setf_written: u64,
    /// `SETF` calls whose target held their text already: nothing was written, which is how a call that its own write sets off again comes to rest.
    pub setf_same: u64,
    /// `SETF` calls dropped for the loop budget: past `MAX_SETF_WRITES` writes, past `MAX_SETF_ROUNDS` rounds, past `MAX_SETF_QUEUED` calls in one pass, or
    /// reached by a commit whose budget ran out.
    pub setf_dropped: u64,
    /// `SETF` writes the model refused (a row marked deleted, a limit of a sheet).
    pub setf_refused: u64,
    /// The rounds of `SETF` writes the commit made: each worked out again the cells the one before wrote.
    pub setf_rounds: u64,
}

impl CommitReport {
    /// Adds what a later pass of the same commit did.
    pub(crate) fn absorb(&mut self, next: &CommitReport) {
        self.written = self.written.saturating_add(next.written);
        self.added = self.added.saturating_add(next.added);
        self.unchanged = self.unchanged.saturating_add(next.unchanged);
        self.skipped = self.skipped.saturating_add(next.skipped);
        self.refused = self.refused.saturating_add(next.refused);
        self.budget_exhausted |= next.budget_exhausted;
        self.memory_exhausted |= next.memory_exhausted;
        self.stats.absorb(&next.stats);
        self.setf_written = self.setf_written.saturating_add(next.setf_written);
        self.setf_same = self.setf_same.saturating_add(next.setf_same);
        self.setf_dropped = self.setf_dropped.saturating_add(next.setf_dropped);
        self.setf_refused = self.setf_refused.saturating_add(next.setf_refused);
        self.setf_rounds = self.setf_rounds.saturating_add(next.setf_rounds);
    }
}
