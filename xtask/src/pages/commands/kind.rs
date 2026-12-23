//! Whether an engine command reads or edits.

/// What a successful call of an engine command does to the journal: a query reads and is not journaled, an edit is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    Query,
    Edit,
}

impl Kind {
    pub(super) fn word(self) -> &'static str {
        match self {
            Kind::Query => "query",
            Kind::Edit => "edit",
        }
    }
}
