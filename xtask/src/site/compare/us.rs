//! The DiaCraft cell of a row.

use super::Score;
use crate::site::compare::value::Value;

/// The DiaCraft cell of a row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Us {
    /// Computed from the checklist rows the row names, in the data's order.
    Checklist { value: Value, items: Vec<(String, Score)> },
    /// A row that names no checklist row: the value and the document it was read from.
    Manual { value: Value, source: String, note: String },
}

impl Us {
    pub(super) fn value(&self) -> Value {
        match self {
            Self::Checklist { value, .. } | Self::Manual { value, .. } => *value,
        }
    }
}
