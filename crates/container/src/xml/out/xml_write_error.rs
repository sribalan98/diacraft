//! Why a tree could not be written.

use std::fmt;

/// Why a tree could not be written.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum XmlWriteError {
    /// A character XML 1.0 does not allow, in text, an attribute value, CDATA, a comment or an instruction. `what` says where; `ch` is the
    /// character's number.
    NotXmlChar { what: &'static str, ch: u32 },
    /// An element or attribute name that is not an XML name. The name is cut to 64 characters.
    BadName(String),
    /// An element with two attributes of one name.
    DuplicateAttribute(String),
    /// A comment or an instruction that cannot be written as it is: `--` or a final `-` in a comment, `?>` in an instruction, an
    /// instruction target that is not a name or is `xml`.
    BadNode(&'static str),
}

impl fmt::Display for XmlWriteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            XmlWriteError::NotXmlChar { what, ch } => write!(f, "{what} holds the character U+{ch:04X}, which XML cannot hold"),
            XmlWriteError::BadName(name) => write!(f, "\"{}\" is not an XML name", name.escape_debug()),
            XmlWriteError::DuplicateAttribute(name) => write!(f, "an element has the attribute \"{}\" twice", name.escape_debug()),
            XmlWriteError::BadNode(why) => write!(f, "{why}"),
        }
    }
}

impl std::error::Error for XmlWriteError {}
