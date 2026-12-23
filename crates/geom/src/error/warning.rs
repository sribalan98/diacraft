//! A row that was skipped or drawn by a fallback, by its index in the rows given.

use crate::WarningKind;

/// A row that was skipped or drawn by a fallback, by its index in the rows given.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Warning {
    /// Index of the row in the slice given to `build_paths`.
    pub row: usize,
    pub kind: WarningKind,
}

impl std::fmt::Display for Warning {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "row {}: {}", self.row, self.kind)
    }
}
