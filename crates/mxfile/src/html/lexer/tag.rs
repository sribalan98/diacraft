//! A start tag: its name as written, its first attributes as written, and whether it ended in `/>`.

/// Most attributes a tag keeps. A tag with more has the rest read and left out: the attributes this reader looks at (`style`, `face`, `size`, `color`, `href`) come first in any
/// real label.
pub(in crate::html) const MAX_ATTRS: usize = 16;
/// A start tag: its name as written, its first attributes as written, and whether it ended in `/>`.
#[derive(Debug)]
pub(in crate::html) struct Tag<'a> {
    pub(in crate::html) name: &'a str,
    attrs: [(&'a str, &'a str); MAX_ATTRS],
    count: usize,
    pub(in crate::html) self_close: bool,
}

impl<'a> Tag<'a> {
    pub(super) fn empty() -> Tag<'a> {
        Tag { name: "", attrs: [("", ""); MAX_ATTRS], count: 0, self_close: false }
    }

    pub(super) fn reset(&mut self, name: &'a str) {
        self.name = name;
        self.count = 0;
        self.self_close = false;
    }

    pub(super) fn push(&mut self, name: &'a str, value: &'a str) {
        if let Some(slot) = self.attrs.get_mut(self.count) {
            *slot = (name, value);
            self.count += 1;
        }
    }

    /// The value, as written, of the first attribute called `name` (ASCII case does not matter): empty for an attribute with no value.
    pub(in crate::html) fn attr(&self, name: &str) -> Option<&'a str> {
        self.attrs.get(..self.count)?.iter().find(|(n, _)| n.eq_ignore_ascii_case(name)).map(|(_, v)| *v)
    }
}
