//! What a style's ODF data says in an earlier version's form, and what of it rides so that a read gives it back.

/// What a style's ODF data says in an earlier version's form, and what of it rides so that a read gives it back.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Older {
    /// The unmapped properties left out, with their values.
    pub dropped: Vec<(String, String)>,
    /// The names given to list styles that had none.
    pub named: Vec<String>,
    /// The label widths brought to 0: (the list style's name as written, the level, the width the source had).
    pub labels: Vec<(String, String, String)>,
}

impl Older {
    /// Whether nothing was in an earlier version's form.
    pub(crate) fn is_empty(&self) -> bool {
        self.dropped.is_empty() && self.named.is_empty() && self.labels.is_empty()
    }
}
