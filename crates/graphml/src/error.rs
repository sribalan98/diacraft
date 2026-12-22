//! Why a file is refused, in words.

use std::fmt;

use diacraft_container::xml::{XmlError, XmlText, offset_in_text};

/// Most characters of what the parser says that a refusal holds.
const MAX_PARSER_CHARS: usize = 160;

/// What kind of trouble a refusal is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ErrorKind {
    /// The root is not GraphML's, or the file holds no graph.
    NotGraphml,
    /// The XML is damaged, is in an encoding the reader does not take, or holds a document type or an entity.
    Damaged,
    /// A limit of the reader is passed.
    TooLarge,
    /// There is not enough memory left for the graph.
    OutOfMemory,
}

/// A refusal. The words hold numbers and what the parser says, which may name an element of the file, and are short whatever the file holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Error {
    pub kind: ErrorKind,
    pub words: String,
}

impl Error {
    pub(crate) fn not_graphml(words: &str) -> Error {
        Error { kind: ErrorKind::NotGraphml, words: words.to_owned() }
    }

    /// More than `most` of `what`.
    pub(crate) fn too_many(most: usize, what: &str) -> Error {
        Error { kind: ErrorKind::TooLarge, words: format!("the file holds more than {most} {what}") }
    }

    pub(crate) fn memory() -> Error {
        Error { kind: ErrorKind::OutOfMemory, words: "the graph needs more memory than is left".to_owned() }
    }

    /// What the parser said of `bytes`.
    pub(crate) fn of_xml(error: &XmlError, bytes: &[u8]) -> Error {
        let damaged = |words: String| Error { kind: ErrorKind::Damaged, words };
        match error {
            XmlError::TooDeep { limit } => Error::too_many(*limit, "levels of elements inside each other"),
            XmlError::TooManyNodes { limit } => Error::too_many(*limit, "XML items"),
            XmlError::AttributeTooLarge { limit } => Error::too_many(*limit, "bytes in one attribute"),
            XmlError::EntityRefused { offset, what } => {
                let (line, column) = place(bytes, *offset);
                damaged(format!("the XML holds {} at line {line}, column {column}, which is refused", quoted(what)))
            }
            XmlError::Malformed { offset, message } => {
                let (line, column) = place(bytes, *offset);
                damaged(format!("the XML cannot be read at line {line}, column {column}: {}", quoted(message)))
            }
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        out.write_str(&self.words)
    }
}

impl std::error::Error for Error {}

/// What the parser says, with nothing in it that could deceive where it is shown.
fn quoted(message: &str) -> String {
    message.escape_debug().take(MAX_PARSER_CHARS).collect()
}

/// The line and the column, both from 1, that `offset` bytes into the text of `bytes` is at. The parser counts the bytes of a byte order mark, which is no part of the text.
fn place(bytes: &[u8], offset: usize) -> (usize, usize) {
    let offset = offset_in_text(bytes, offset);
    match XmlText::new(bytes) {
        Ok(text) => place_in(text.as_str().as_bytes(), offset),
        // Bytes that are no text in their encoding are counted as they are.
        Err(_) => place_in(bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]).unwrap_or(bytes), offset),
    }
}

fn place_in(text: &[u8], offset: usize) -> (usize, usize) {
    let before = text.get(..offset.min(text.len())).unwrap_or_default();
    let start = before.iter().rposition(|byte| *byte == b'\n').map_or(0, |at| at.saturating_add(1));
    let line = before.iter().filter(|byte| **byte == b'\n').count().saturating_add(1);
    // A column is a character: the bytes that go on with one are not counted.
    let column = before.get(start..).unwrap_or_default().iter().filter(|byte| (**byte & 0xC0) != 0x80).count().saturating_add(1);
    (line, column)
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/graphml/src/error/tests.rs"]
mod tests;
