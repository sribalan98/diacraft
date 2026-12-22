//! Why the canonical form of a part could not be built: the parser's limit, or the expansion of the qualified values past its own.

use crate::xml::XmlError;

/// Why the canonical form of a part could not be built: the parser's limit, or the expansion of the qualified values past its own.
#[derive(Debug)]
pub(super) enum Refusal {
    Xml(XmlError),
    Values,
}

impl From<XmlError> for Refusal {
    fn from(error: XmlError) -> Refusal {
        Refusal::Xml(error)
    }
}
