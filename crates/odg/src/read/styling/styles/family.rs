//! The style families the reader maps.

/// The style families the reader maps.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Family {
    Graphic,
    Paragraph,
    Text,
}

impl Family {
    pub(super) fn of(word: &str) -> Option<Family> {
        match word {
            "graphic" => Some(Family::Graphic),
            "paragraph" => Some(Family::Paragraph),
            "text" => Some(Family::Text),
            _ => None,
        }
    }
}
