//! How much work and memory an evaluation may use.

/// How much work and memory an evaluation may use. A step is meant to stand for a bounded cost, and does wherever work is charged:
/// a node of a formula, a cell read, each [`rules::UNITS_PER_STEP`](crate::rules::UNITS_PER_STEP)
/// bytes of text a function reads, copies, builds or parses, and each place walked, listed or copied (a shape, a master, a style, a tie, a
/// binding, an item of a list), charged before the work is done or, for a listing that is built once and kept (`names.rs`, `shapes.rs`),
/// as it is built. Past the steps or the bytes the run ends as `budget_exhausted` and no more is worked out.
///
/// **What the steps do not bound:** the write phase of [`commit`](crate::commit), which goes through the document model's `write_batch`, finds
/// each sheet and row by a scan, and so costs more for a larger sheet or more masters written to (it is bounded by the memory the writes
/// waiting hold); the oracle's one pass over the document and the resolver's own indexes (`doc::Resolver`: built once for a large section or
/// sheet, at the cost of its size); and building the document. Text that the file sets is shared and not copied where a function hands it on
/// (a title, a name, a property, a shape's data), so handing it on costs nothing and whatever reads it pays for its length.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Budget {
    pub steps: u64,
    /// The memory an evaluation may hold at once, in bytes as accounted: the memo of cells worked out, the walks and maps of the oracle,
    /// the writes a commit has not made. The accounting counts what grows with the document (text, keys), not every allocation. A commit of several passes has one such
    /// budget: what an earlier pass wrote, and the document holds, is taken from what a later one may hold.
    pub bytes: u64,
}

impl Budget {
    /// The default for a whole document: see [`rules::DEFAULT_STEPS`](crate::rules::DEFAULT_STEPS) for how it was derived.
    pub const DEFAULT_STEPS: u64 = crate::rules::DEFAULT_STEPS;
    /// The default memory: see [`rules::DEFAULT_BYTES`](crate::rules::DEFAULT_BYTES).
    pub const DEFAULT_BYTES: u64 = crate::rules::DEFAULT_BYTES;

    /// A budget of `steps` with the default memory.
    pub const fn with_steps(steps: u64) -> Budget {
        Budget { steps, bytes: Budget::DEFAULT_BYTES }
    }
}

impl Default for Budget {
    fn default() -> Self {
        Budget { steps: Budget::DEFAULT_STEPS, bytes: Budget::DEFAULT_BYTES }
    }
}
