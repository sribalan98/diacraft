//! What an evaluation did that a report may show: counts, no formula and no value.

/// What an evaluation did that a report may show: counts, no formula and no value.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EvalStats {
    /// Steps taken.
    pub steps: u64,
    /// Cells met again while working themselves out: a cycle.
    pub cycles: u64,
    /// Times the native depth limit was reached.
    pub depth_limit_hits: u64,
    /// Whether the budget ran out, of steps or of memory. Everything after that gives [`LOOP_ERROR`](crate::rules::LOOP_ERROR).
    pub budget_exhausted: bool,
    /// Whether it was the memory that ran out (`budget_exhausted` is then set too).
    pub memory_exhausted: bool,
    /// The most memory held at once, as accounted.
    pub bytes_peak: u64,
    /// Theme answers that took a fallback the theme batch says to warn of: a scheme number no theme part holds, answered by the first part,
    /// and an entry number past its list, answered by the root style's cell or the table.
    /// Counted, so that a report can say so.
    pub theme_fallbacks: u64,
    /// Formula cells worked out: each time a cell's formula was run (a cell read from a memo is not one). A count of work that does not depend on how many
    /// steps a formula costs, so that a test can say a chain of cells was worked out once and not once for each cell that reads it.
    pub cells_worked: u64,
}

impl EvalStats {
    /// Adds the statistics of a later pass of the same commit: the counts sum, the flags are set when either set them, the memory peak is the larger.
    pub(crate) fn absorb(&mut self, next: &EvalStats) {
        self.steps = self.steps.saturating_add(next.steps);
        self.cycles = self.cycles.saturating_add(next.cycles);
        self.depth_limit_hits = self.depth_limit_hits.saturating_add(next.depth_limit_hits);
        self.budget_exhausted |= next.budget_exhausted;
        self.memory_exhausted |= next.memory_exhausted;
        self.bytes_peak = self.bytes_peak.max(next.bytes_peak);
        self.theme_fallbacks = self.theme_fallbacks.saturating_add(next.theme_fallbacks);
        self.cells_worked = self.cells_worked.saturating_add(next.cells_worked);
    }
}
