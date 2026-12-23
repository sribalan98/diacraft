//! What a cell says.

/// What a cell says.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(in crate::site) enum Value {
    Full,
    Partial,
    NotYet,
    Unknown,
}

impl Value {
    pub(super) fn parse(text: &str) -> Option<Self> {
        match text {
            "Full" => Some(Self::Full),
            "Partial" => Some(Self::Partial),
            "Not yet" => Some(Self::NotYet),
            "unknown" => Some(Self::Unknown),
            _ => None,
        }
    }
}
