//! What a clause of a condition asks of the value of its key.

use crate::style::keys::parse_decimal;

/// What a clause of a condition asks of the value of its key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Test {
    /// A number above zero: `name>0`.
    AboveZero,
    /// The number zero: `name=0`.
    Zero,
    /// One of these words, joined by `|`: `name=east|west`.
    OneOf(&'static str),
    /// A word that ends so: `name=*Gw`.
    EndsWith(&'static str),
    /// No value: `name absent`. A key draw.io gives a value of its own is never absent.
    Absent,
}

impl Test {
    /// Whether the value a key has meets the clause. A value that is no number meets neither numeric one.
    pub(super) fn meets(self, value: &str) -> bool {
        match self {
            Test::AboveZero => parse_decimal(value).is_some_and(|n| n > 0.0),
            Test::Zero => parse_decimal(value) == Some(0.0),
            Test::OneOf(words) => words.split('|').any(|word| word == value),
            Test::EndsWith(end) => value.ends_with(end),
            Test::Absent => value.is_empty(),
        }
    }

    /// Whether more than one word meets the clause, so that the clause cannot say which one a file had.
    pub(super) fn has_several(self) -> bool {
        match self {
            Test::OneOf(words) => words.contains('|'),
            Test::EndsWith(_) => true,
            Test::AboveZero | Test::Zero | Test::Absent => false,
        }
    }
}

/// One clause: a key of the style and what is asked of it.
pub(super) fn clause(text: &'static str) -> Option<(&'static str, Test)> {
    let (name, test) = if let Some(name) = text.strip_suffix(" absent") {
        (name, Test::Absent)
    } else if let Some(name) = text.strip_suffix(">0") {
        (name, Test::AboveZero)
    } else {
        match text.split_once('=')? {
            (name, "0") => (name, Test::Zero),
            (name, words) => match words.strip_prefix('*') {
                Some(end) if !end.is_empty() && !end.contains(['*', '|']) => (name, Test::EndsWith(end)),
                None if !words.is_empty() && !words.contains('*') => (name, Test::OneOf(words)),
                _ => return None,
            },
        }
    };
    (!name.is_empty() && !name.contains(['=', '>', ' '])).then_some((name, test))
}
