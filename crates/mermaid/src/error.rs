//! Why a text is refused, in words.

mod refusal;

use std::fmt;

pub(crate) use refusal::Refusal;

/// What kind of trouble a refusal is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ErrorKind {
    /// The bytes are no UTF-8 text.
    NotText,
    /// The text is a diagram of another type, which its first word names (cut to 40 characters).
    OtherDiagram(String),
    /// The text starts as no diagram does.
    NotAFlowchart,
    /// The text is outside the syntax the reader takes.
    Syntax,
    /// A limit of the reader is passed.
    TooLarge,
}

/// A refusal: the line it was met at, counted from 1 in the text as it was given, and the reason. The reason holds no text of the file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Error {
    pub kind: ErrorKind,
    /// `None` for a refusal of the text as a whole.
    pub line: Option<usize>,
    pub words: String,
}

impl fmt::Display for Error {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.line {
            Some(line) => write!(out, "line {line}: {}", self.words),
            None => out.write_str(&self.words),
        }
    }
}

impl std::error::Error for Error {}
