//! Why a formula did not parse.

mod parse_error_kind;

pub use parse_error_kind::ParseErrorKind;

use std::fmt;

/// A formula that does not parse: what went wrong and where.
///
/// A formula that fails keeps its source (`Formula::source`) and so its cached value, and counts as an error class of its
/// own (see [`ParseErrorKind::name`]): it is not a reason to refuse a document.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ParseError {
    /// What went wrong.
    pub kind: ParseErrorKind,
    /// The byte offset in the source where it went wrong. For [`ParseErrorKind::TooLong`] it is the length limit.
    pub offset: usize,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} (at byte {})", self.kind.message(), self.offset)
    }
}

impl std::error::Error for ParseError {}
