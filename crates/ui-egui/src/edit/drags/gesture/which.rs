//! Which end of a connector.

/// Which end of a connector.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::edit) enum Which {
    Begin,
    End,
}

impl Which {
    pub(super) fn word(self) -> &'static str {
        match self {
            Which::Begin => "begin",
            Which::End => "end",
        }
    }
}
