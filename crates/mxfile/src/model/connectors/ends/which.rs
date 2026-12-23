//! Which end of a connector.

/// Which end of a connector.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::model) enum Which {
    Source,
    Target,
}

impl Which {
    pub(in crate::model) fn index(self) -> usize {
        match self {
            Which::Source => 0,
            Which::Target => 1,
        }
    }

    pub(super) fn other(self) -> Which {
        match self {
            Which::Source => Which::Target,
            Which::Target => Which::Source,
        }
    }
}
