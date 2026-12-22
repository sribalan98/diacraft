//! A refusal before its place is known as a line: the byte of the cleaned text it was met at.

use super::{Error, ErrorKind};

/// A refusal before its place is known as a line: the byte of the cleaned text it was met at.
#[derive(Debug)]
pub(crate) struct Refusal {
    pub kind: ErrorKind,
    pub at: usize,
    pub words: String,
}

impl Refusal {
    pub(crate) fn syntax(at: usize, words: &str) -> Refusal {
        Refusal { kind: ErrorKind::Syntax, at, words: words.to_owned() }
    }

    pub(crate) fn too_large(at: usize, words: String) -> Refusal {
        Refusal { kind: ErrorKind::TooLarge, at, words }
    }

    /// The refusal on `line` of the text as it was given. A limit is passed by the text as a whole.
    pub(crate) fn placed_at(self, line: u32) -> Error {
        let line = usize::try_from(line).unwrap_or(usize::MAX);
        Error { line: (self.kind != ErrorKind::TooLarge).then_some(line), kind: self.kind, words: self.words }
    }
}
