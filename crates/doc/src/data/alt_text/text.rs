//! One of the two texts of a sheet, as [`read`](crate::data::alt_text::read) finds it.

use super::Where;

/// One of the two texts of a sheet, as [`read`](crate::data::alt_text::read) finds it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Text<'a> {
    /// The text: the value as it is. Empty when the row is missing, deleted, an error or holds no value.
    pub text: &'a str,
    /// Where the value stands.
    pub from: Where,
    /// The formula the cell holds, when it holds one that is not a string constant (the window shows the formula's text, and the exports use the result in `text`).
    pub formula: Option<&'a str>,
    /// The cell is protected by `GUARD`, on the sheet or by inheritance.
    pub guarded: bool,
}

impl Text<'_> {
    /// Whether the text holds a character that is not white space.
    pub fn has_text(&self) -> bool {
        !is_blank(self.text)
    }
}

/// Whether `text` holds no character that is not white space, by Unicode's `White_Space` (a no-break space is white space and a middle dot is not).
pub fn is_blank(text: &str) -> bool {
    text.chars().all(char::is_whitespace)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/doc/src/data/alt_text/text/tests.rs"]
mod tests;
