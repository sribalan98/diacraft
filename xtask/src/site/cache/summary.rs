//! What the check found.

/// What the check found.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(in crate::site) struct Summary {
    /// Files named by their own hash, each kept for a year.
    pub(in crate::site) kept: usize,
    /// The other files, each asked about on every visit.
    pub(in crate::site) revalidated: usize,
    /// HTML pages, each with its policy.
    pub(in crate::site) pages: usize,
}

impl Summary {
    /// The line `cargo xtask site` prints.
    pub(in crate::site) fn line(&self) -> String {
        format!(
            "site: caching: {} files named by their own hash are kept for a year, {} are asked about on every visit, and {} pages have one content security policy",
            self.kept, self.revalidated, self.pages
        )
    }
}
