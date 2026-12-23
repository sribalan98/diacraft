//! What a run's language is.

use super::Tag;

/// What a run's language is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Effective {
    /// A language, which may have no dictionary on this machine.
    Language(Tag),
    /// No language: not checked, not marked, not corrected, and shaped with no language.
    None,
}

impl Effective {
    /// The language's tag, or `None` for no language.
    pub fn tag(&self) -> Option<&Tag> {
        match self {
            Effective::Language(tag) => Some(tag),
            Effective::None => None,
        }
    }

    /// The language as the shaper and `Case` are handed it: the tag in canonical case, and empty for no language.
    pub fn shaping(&self) -> &str {
        self.tag().map_or("", Tag::as_str)
    }
}
