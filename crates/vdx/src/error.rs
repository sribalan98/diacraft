//! Why a file is not opened.

mod place;

pub use place::Place;

use std::fmt;

use diacraft_container::xml::XmlError;
use diacraft_doc::DocError;
use diacraft_sheetxml::{LimitError, LimitKind};

/// Why a legacy XML drawing is refused. The words hold numbers and the parser's own text, never a path and no content of the drawing.
#[derive(Debug)]
pub enum Error {
    /// The root is not the vocabulary's: another program's XML, or none.
    NotLegacyXml,
    /// The XML is damaged, declares an encoding it is not in, or holds a document type or an entity.
    Xml { error: XmlError, at: Place },
    /// The file holds more of something than a read takes: what, and the most.
    TooMuch { what: &'static str, most: u64 },
    /// The memory the read may hold is spent.
    NoRoom,
    /// The model refuses what was read.
    Model(DocError),
}

impl Error {
    /// What the parser said of `bytes`.
    pub(crate) fn of_xml(error: XmlError, bytes: &[u8]) -> Error {
        match error {
            XmlError::TooDeep { limit } => Error::TooMuch { what: "levels of nested elements", most: limit as u64 },
            XmlError::TooManyNodes { limit } => Error::TooMuch { what: "XML items", most: limit as u64 },
            XmlError::AttributeTooLarge { limit } => Error::TooMuch { what: "bytes in one attribute", most: limit as u64 },
            XmlError::Malformed { offset, .. } | XmlError::EntityRefused { offset, .. } => Error::Xml { at: Place::of(bytes, offset), error },
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::NotLegacyXml => f.write_str("this is not a legacy XML drawing: its root is not the one the format has"),
            Error::Xml { error: XmlError::EntityRefused { what, .. }, at } => {
                write!(f, "the XML holds {} at line {}, column {}, which is refused", what.escape_debug(), at.line, at.column)
            }
            Error::Xml { error: XmlError::Malformed { message, .. }, at } => {
                write!(f, "the XML is not well-formed at line {}, column {}: {}", at.line, at.column, message.escape_debug())
            }
            Error::Xml { error, .. } => error.fmt(f),
            Error::TooMuch { what, most } => write!(f, "the file holds more than {most} {what}"),
            Error::NoRoom => f.write_str("there is not enough memory to read this file"),
            Error::Model(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for Error {}

impl From<LimitError> for Error {
    fn from(error: LimitError) -> Error {
        match error.kind {
            LimitKind::Bytes => Error::NoRoom,
            kind => Error::TooMuch { what: kind.what(), most: error.max },
        }
    }
}

impl From<DocError> for Error {
    fn from(error: DocError) -> Error {
        Error::Model(error)
    }
}
