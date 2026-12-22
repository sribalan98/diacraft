//! A pair of the second page: the column's identity and what it is compared with.

use serde_json::{Value, json};

use super::Target;

/// A pair of the second page: the column's identity and what it is compared with.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Pair {
    pub(super) column: String,
    pub(super) target: Target,
}

impl Pair {
    /// The pair as `data.autolink` takes it.
    pub(super) fn json(&self) -> Value {
        match &self.target {
            Target::Text => json!({"column": self.column, "to": "text"}),
            Target::Name => json!({"column": self.column, "to": "name"}),
            Target::Field(label) => json!({"column": self.column, "to": "field", "label": label}),
        }
    }
}
