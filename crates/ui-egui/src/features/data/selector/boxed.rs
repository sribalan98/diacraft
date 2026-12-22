//! A box over a page: it changes the choices only at its OK.

use super::RangeBox;

/// A box over a page: it changes the choices only at its OK.
pub(super) enum Boxed {
    /// Which columns are ticked.
    Columns(Vec<bool>),
    /// Which rows are ticked, and the words of those the list shows.
    Rows {
        ticked: Vec<bool>,
        listed: Vec<String>,
    },
    Range(RangeBox),
}

impl Boxed {
    pub(super) fn word(&self) -> &'static str {
        match self {
            Boxed::Columns(_) => "columns",
            Boxed::Rows { .. } => "rows",
            Boxed::Range(_) => "range",
        }
    }

    pub(super) fn title(&self) -> &'static str {
        match self {
            Boxed::Columns(_) => "Select Columns",
            Boxed::Rows { .. } => "Select Rows",
            Boxed::Range(_) => "Select Custom Range",
        }
    }
}
