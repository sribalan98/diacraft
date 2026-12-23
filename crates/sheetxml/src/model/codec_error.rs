//! Why a model could not be encoded or decoded.

use std::fmt;

use diacraft_container::xml::XmlWriteError;

/// Why a model could not be encoded or decoded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CodecError {
    /// A cap of the model, of the XML reader, or of the budget, and the number it passes.
    Limit { what: &'static str, max: u64 },
    /// A part that is not what the vocabulary says: `part` names it (`document`, `page`, ...), and `why` the damage, in words.
    Malformed { part: String, why: &'static str },
    /// A tree the XML writer refused.
    Xml(XmlWriteError),
}

impl CodecError {
    /// The class word: `model_too_complex`, `model_malformed` or `model_xml`.
    pub fn class(&self) -> &'static str {
        match self {
            CodecError::Limit { .. } => "model_too_complex",
            CodecError::Malformed { .. } => "model_malformed",
            CodecError::Xml(_) => "model_xml",
        }
    }

    pub(crate) fn malformed(part: &str, why: &'static str) -> CodecError {
        CodecError::Malformed { part: part.to_owned(), why }
    }
}

impl fmt::Display for CodecError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CodecError::Limit { what, max } => write!(f, "the drawing holds more than {max} {what}"),
            CodecError::Malformed { part, why } => write!(f, "the {part} part is damaged: {why}"),
            CodecError::Xml(e) => write!(f, "a part cannot be written: {e}"),
        }
    }
}

impl std::error::Error for CodecError {}

impl From<XmlWriteError> for CodecError {
    fn from(e: XmlWriteError) -> CodecError {
        CodecError::Xml(e)
    }
}

impl From<diacraft_doc::DocError> for CodecError {
    fn from(e: diacraft_doc::DocError) -> CodecError {
        match e {
            diacraft_doc::DocError::Limit { what, max } => CodecError::Limit { what, max: u64::try_from(max).unwrap_or(u64::MAX) },
            diacraft_doc::DocError::TooManyPages => {
                CodecError::Limit { what: "pages", max: u64::try_from(diacraft_doc::MAX_PAGES).unwrap_or(u64::MAX) }
            }
            diacraft_doc::DocError::BadName(_) => CodecError::malformed("document", "a name that is empty or too long"),
            _ => CodecError::malformed("document", "a model that breaks the model's own rules"),
        }
    }
}
