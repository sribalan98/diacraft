//! A tag's name, its attributes and whether it closes itself.

use crate::label::Align;

/// A tag's name, its attributes and whether it closes itself.
pub(super) struct Tag<'a> {
    pub(super) name: &'a str,
    pub(super) attributes: Vec<(&'a str, &'a str)>,
    pub(super) closed: bool,
}

impl Tag<'_> {
    pub(super) fn value(&self, key: &str) -> Option<&str> {
        self.attributes.iter().find(|(name, _)| name.eq_ignore_ascii_case(key)).map(|(_, value)| *value)
    }

    pub(super) fn is(&self, name: &str) -> bool {
        self.name.eq_ignore_ascii_case(name)
    }

    /// The value of `key` as an alignment.
    pub(super) fn align(&self, key: &str) -> Option<Align> {
        match self.value(key)? {
            value if value.eq_ignore_ascii_case("left") => Some(Align::Left),
            value if value.eq_ignore_ascii_case("right") => Some(Align::Right),
            value if value.eq_ignore_ascii_case("center") => Some(Align::Centre),
            _ => None,
        }
    }
}
