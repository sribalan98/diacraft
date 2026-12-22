//! A fingerprint of a sheet, and what it cost to take, which is also what a comparison of two sheets that hash alike costs.

/// A fingerprint of a sheet, and what it cost to take, which is also what a comparison of two sheets that hash alike costs.
pub(super) struct Print {
    pub(super) hash: u64,
    pub(super) nodes: usize,
    pub(super) bytes: usize,
}

impl Print {
    /// The cost in the meter's units: a node is one, and 32 bytes of text are one (as the survey counts a formula's source).
    pub(super) fn cost(&self) -> usize {
        self.nodes.saturating_add(self.bytes / 32)
    }
}
