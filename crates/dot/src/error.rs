//! Why a file is refused, in words.

mod refusal;

use std::fmt;

pub(crate) use refusal::Refusal;

/// What kind of trouble a refusal is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ErrorKind {
    /// The file is no DOT graph: it does not start with `graph`, `digraph` or `strict`, or it is no text.
    NotDot,
    /// The text breaks the grammar.
    Syntax,
    /// A limit of the reader is passed.
    TooLarge,
    /// There is not enough memory left for the graph.
    OutOfMemory,
}

/// A refusal: the line it was met at, counted from 1, and the reason. The words hold no text of the file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Error {
    pub kind: ErrorKind,
    pub line: usize,
    pub words: String,
}

impl fmt::Display for Error {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(out, "line {}: {}", self.line, self.words)
    }
}

impl std::error::Error for Error {}
