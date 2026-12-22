//! Delimited fields are literal text, including IDs with leading zeroes.

use std::borrow::Cow;
use std::sync::Arc;

/// Delimited fields are literal text, including IDs with leading zeroes. Workbook values are
/// stored cell values. Numeric formatting does not change a number, except that a number a cell's
/// style shows as a date is that date; formulas use only saved results.
#[derive(Clone, Debug, PartialEq)]
pub enum Cell {
    Blank,
    Text(Arc<str>),
    Number(f64),
    Boolean(bool),
    Date(Arc<str>),
    Error(Arc<str>),
}

impl Cell {
    /// Unformatted value for a field label or an identity mapping.
    pub fn display(&self) -> Cow<'_, str> {
        match self {
            Self::Blank => Cow::Borrowed(""),
            Self::Text(s) | Self::Date(s) | Self::Error(s) => Cow::Borrowed(s),
            Self::Number(n) => Cow::Owned(n.to_string()),
            Self::Boolean(b) => Cow::Borrowed(if *b { "TRUE" } else { "FALSE" }),
        }
    }

    pub(super) fn text_bytes(&self) -> usize {
        match self {
            Self::Text(s) | Self::Date(s) | Self::Error(s) => s.len(),
            _ => 0,
        }
    }
}
