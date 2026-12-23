//! What a flat drawing's root says it is: the media type on `office:mimetype`, sorted.

use crate::Variant;
use crate::package::{DRAWING_MEDIA_TYPE, TEMPLATE_MEDIA_TYPE};

/// What a flat drawing's root says it is: the media type on `office:mimetype`, sorted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Claim {
    /// The drawing media type.
    Drawing,
    /// The drawing template's.
    Template,
    /// The media type of another kind of ODF document (a text, a spreadsheet, a presentation...): refused.
    Other(String),
    /// No `office:mimetype`: read as a drawing, with the warning, word `absent`.
    Absent,
    /// Another value, such as `…graphics-flat-xml`: read as a drawing, with the warning, word `unrecognised`.
    Unrecognised,
}

impl Claim {
    /// The claim of `media`.
    pub(crate) fn of(media: Option<&str>) -> Claim {
        match media {
            None => Claim::Absent,
            Some(DRAWING_MEDIA_TYPE) => Claim::Drawing,
            Some(TEMPLATE_MEDIA_TYPE) => Claim::Template,
            Some(other) if is_other_kind(other) => Claim::Other(other.to_owned()),
            Some(_) => Claim::Unrecognised,
        }
    }

    /// The variant [`crate::sniff`] gives: a drawing or a template by what it says, a drawing for what says nothing it knows, and none for another
    /// kind of document.
    pub(crate) fn variant(&self) -> Option<Variant> {
        match self {
            Claim::Drawing | Claim::Absent | Claim::Unrecognised => Some(Variant::Drawing),
            Claim::Template => Some(Variant::Template),
            Claim::Other(_) => None,
        }
    }
}

/// Whether `media` is the media type of an ODF document that is not a drawing (ODF 1.4 Part 3 §2.2.3 to §2.2.10): a text (and its master and web
/// forms), a spreadsheet, a presentation, a chart, a formula, an image, a database; each with or without `-template` or `-flat-xml`.
fn is_other_kind(media: &str) -> bool {
    let Some(kind) = media.strip_prefix("application/vnd.oasis.opendocument.") else { return false };
    let kind = kind.strip_suffix("-flat-xml").or_else(|| kind.strip_suffix("-template")).unwrap_or(kind);
    matches!(kind, "text" | "text-master" | "text-web" | "spreadsheet" | "presentation" | "chart" | "formula" | "image" | "database")
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/package/flat/claim/tests.rs"]
mod tests;
