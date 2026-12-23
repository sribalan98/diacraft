//! The cells of a document that are not candidates, because there is no formula to work out.

/// The cells of a document that are not candidates, because there is no formula to work out. Counted so that every cell is in one place.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NotFormulas {
    /// A `V` and no `F`: a constant (lists the combinations).
    pub value_only: u64,
    /// `F="No Formula"`.
    pub no_formula: u64,
    /// A cell in a section or row marked `Del`, formula or not.
    pub deleted: u64,
    /// Of the cells above, those that carry an `E`: nothing here can check an error on a cell with no formula (`E` and `V` with no `F`
    /// in 409 files). Counted in addition, not instead.
    pub with_saved_error: u64,
}

impl NotFormulas {
    /// Every cell that is not a candidate.
    pub fn total(&self) -> u64 {
        self.value_only + self.no_formula + self.deleted
    }
}
