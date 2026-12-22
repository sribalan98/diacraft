//! One field of a shape, as its row holds it.

use super::Kind;

/// One field of a shape, as its row holds it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Field {
    /// The row's name, which formulas read as `Prop.<name>`.
    pub row: String,
    pub label: String,
    /// What the value is read as: a row of an unknown type is a string's.
    pub kind: Kind,
    /// Whether the `Type` cell names one of the eight kinds; a row whose cell holds another number or a text is of an unknown type.
    pub known: bool,
    /// The whole number the `Type` cell holds (0 when it has none), `None` for a fraction or a text: kept as it is until a type is given.
    pub type_code: Option<i64>,
    pub format: String,
    /// The `V` of the `Value` cell, and its `U`.
    pub value: String,
    pub unit: Option<String>,
    /// The formula of the `Value` cell, when it has one.
    pub formula: Option<String>,
    /// What the field shows: the value through its format.
    pub shown: String,
    pub prompt: String,
    pub sort_key: String,
    pub invisible: bool,
    pub ask: bool,
    /// The `LangID` cell's text, as the row holds it: a tag such as `en-US`, or a number a file holds.
    pub lang_id: Option<String>,
    pub calendar: Option<u32>,
    /// A list's items, empty for any other kind.
    pub items: Vec<String>,
}

impl Field {
    /// The word the commands give the type by: the kind's, or `unknown`.
    pub(crate) fn type_word(&self) -> &'static str {
        if self.known { self.kind.word() } else { "unknown" }
    }
}
