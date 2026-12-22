//! Why a layout was not made.

use std::fmt;

/// Why a layout was not made. The shapes are not changed: a layout only gives places.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Error {
    /// What was given is not a graph that can be laid out: a size or a place that is not a number, an end of a connector that names no shape, a compact tree whose two
    /// sides are on the same axis. The words say which.
    Invalid(String),
    /// The diagram is larger than a layout is made for. The words say the limit.
    TooLarge(String),
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::Invalid(words) | Error::TooLarge(words) => f.write_str(words),
        }
    }
}

impl std::error::Error for Error {}
