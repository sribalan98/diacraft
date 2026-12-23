//! A cap was passed: which, and its number.

use super::LimitKind;

/// A cap was passed: which, and its number. The reading is over and what it built is not to be used.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LimitError {
    /// Which cap was passed.
    pub kind: LimitKind,
    /// The cap's number: what the file holds more than.
    pub max: u64,
}

impl std::fmt::Display for LimitError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "the file holds more than {} {}", self.max, self.kind.what())
    }
}

impl std::error::Error for LimitError {}
