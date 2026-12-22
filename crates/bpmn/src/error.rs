//! Why a file is refused, in words.

use std::fmt;

/// What kind of trouble a refusal is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ErrorKind {
    /// The file is no XML, or XML that is not well formed.
    NotXml,
    /// The file holds a document type or an entity, which are never read.
    DocumentType,
    /// The root is no `definitions` element of the model's namespace.
    NotAModel,
    /// A limit of the reader is passed.
    TooLarge,
    /// There is not enough memory left for the file.
    OutOfMemory,
}

/// A refusal: its kind, the line it was met at, counted from 1, where one is known, and the reason. The words hold no text of the file but a name of its markup.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Error {
    pub kind: ErrorKind,
    pub line: Option<usize>,
    pub words: String,
}

impl Error {
    pub(crate) fn new(kind: ErrorKind, words: impl Into<String>) -> Error {
        Error { kind, line: None, words: words.into() }
    }

    pub(crate) fn too_large(words: impl Into<String>) -> Error {
        Error::new(ErrorKind::TooLarge, words)
    }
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
