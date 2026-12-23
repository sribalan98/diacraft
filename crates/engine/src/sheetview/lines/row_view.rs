//! A row of a section, as a line shows it.

use serde_json::{Value, json};

/// A row of a section, as a line shows it.
#[derive(Clone, Debug, PartialEq)]
pub struct RowView {
    /// A named row's name, or an indexed row's number as a reference spells it.
    pub key: Value,
    /// What the Row column shows: a named row's reference name (`Prop.Cost`), an indexed row's number.
    pub label: String,
    /// The row type `T` (`LineTo`).
    pub row_type: Option<String>,
    /// `local` when the sheet holds the row, `inherited` when only a master or a style does.
    pub origin: &'static str,
}

impl RowView {
    pub fn json(&self) -> Value {
        json!({"key": self.key, "label": self.label, "type": self.row_type, "origin": self.origin})
    }
}
