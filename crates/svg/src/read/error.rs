//! Why a read refused, and what it says beside a drawing it made.
//!
//! **No error holds file content** beyond the name of an SVG element or feature from this module's own list: pasted data is hostile, and a
//! message goes to a person and to a log.

mod feature;
mod note_kind;

pub use feature::Feature;
pub use note_kind::{Note, NoteKind};

use std::fmt;

/// Why [`crate::read::read`] gives nothing. A refused read changes nothing: it returns no shapes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ReadError {
    /// The bytes are not an SVG: not XML, or XML whose root is not `svg`.
    NotSvg,
    /// XML that cannot be read: broken, a document type with declarations, an unknown encoding or too much of it.
    Xml {
        /// The XML reader's class word (`xml_malformed`, `xml_entity_refused`, `xml_too_complex` for too much or too deep).
        class: &'static str,
    },
    /// A value that cannot be read, of an element and attribute named from the reader's own list.
    Malformed {
        /// The element.
        element: &'static str,
        /// What is wrong.
        what: &'static str,
    },
    /// A budget passed.
    TooLarge {
        /// What there was too much of.
        what: &'static str,
        /// The most there may be.
        limit: u64,
    },
    /// Visible content with no editable mapping.
    Unsupported {
        /// Each kind found, once, in a fixed order.
        features: Vec<Feature>,
    },
    /// The SVG draws nothing.
    Empty,
}

impl ReadError {
    /// A stable word for the kind of refusal.
    pub fn class(&self) -> &'static str {
        match self {
            ReadError::NotSvg => "svg_not_svg",
            ReadError::Xml { class } => class,
            ReadError::Malformed { .. } => "svg_malformed",
            ReadError::TooLarge { .. } => "svg_too_large",
            ReadError::Unsupported { .. } => "svg_unsupported",
            ReadError::Empty => "svg_empty",
        }
    }
}

impl fmt::Display for ReadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ReadError::NotSvg => f.write_str("The data is not an SVG drawing."),
            ReadError::Xml { .. } => f.write_str("The SVG drawing cannot be read: its XML is broken or not allowed."),
            ReadError::Malformed { element, what } => write!(f, "The SVG drawing cannot be read: a {element} element has {what}."),
            ReadError::TooLarge { what, limit } => write!(f, "The SVG drawing is too large: it holds more than {limit} {what}."),
            ReadError::Unsupported { features } => {
                f.write_str("The SVG drawing cannot be turned into shapes. It uses ")?;
                for (i, feature) in features.iter().enumerate() {
                    if i > 0 {
                        f.write_str(if i + 1 == features.len() { " and " } else { ", " })?;
                    }
                    f.write_str(feature.words())?;
                }
                f.write_str(".")
            }
            ReadError::Empty => f.write_str("The SVG drawing holds nothing to draw."),
        }
    }
}

impl std::error::Error for ReadError {}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/svg/src/read/error/tests.rs"]
mod tests;
