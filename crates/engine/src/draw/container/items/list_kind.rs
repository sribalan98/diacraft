//! What kind of list a shape is.

/// What kind of list a shape is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ListKind {
    /// A UML classifier's list, or a database entity's laid out as one.
    Classifier,
    /// The list of lanes of a cross-functional flowchart.
    Lanes,
    /// The list of its phases.
    Phases,
    /// Any other list: it moves with its members and nothing lays it out.
    Other,
}

impl ListKind {
    /// The word programs read: `classifier`, `lanes`, `phases` or `other`.
    pub fn word(self) -> &'static str {
        match self {
            ListKind::Classifier => "classifier",
            ListKind::Lanes => "lanes",
            ListKind::Phases => "phases",
            ListKind::Other => "other",
        }
    }
}
