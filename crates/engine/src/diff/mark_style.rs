//! How the outline of an item is drawn over the page.

/// How the outline of an item is drawn over the page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MarkStyle {
    /// A shape in both drawings that differs.
    Changed,
    /// A shape only this drawing holds.
    OnlyHere,
    /// Where a shape stood that only the other drawing holds.
    OnlyThere,
}

impl MarkStyle {
    /// The word of the answer.
    pub fn id(self) -> &'static str {
        match self {
            MarkStyle::Changed => "changed",
            MarkStyle::OnlyHere => "only_here",
            MarkStyle::OnlyThere => "only_there",
        }
    }
}
