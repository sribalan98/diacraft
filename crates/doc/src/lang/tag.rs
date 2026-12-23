//! A well-formed language tag in canonical case: the language in lower case, a script in title case, a region in upper case and every other subtag in lower case (RFC 5646 2.1.1).

use std::fmt;
use std::sync::Arc;

/// A well-formed language tag in canonical case: the language in lower case, a script in title case, a region in upper case and every other subtag in lower case
/// (RFC 5646 2.1.1). It is cheap to clone. Two tags are equal when they are the same language written the same way once the case is made canonical, so `en-us` and
/// `en-US` give equal tags; nothing here knows `en-GB` and `en-UK` to be near each other.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Tag {
    pub(super) text: Arc<str>,
    /// The bytes of `text` that hold the script subtag and the region subtag, when the tag has one. An irregular grandfathered tag names neither.
    pub(super) script: Option<(u8, u8)>,
    pub(super) region: Option<(u8, u8)>,
}

impl Tag {
    /// The tag in canonical case.
    pub fn as_str(&self) -> &str {
        &self.text
    }

    /// The first subtag: the language (`en`), or `x` for a tag of private use alone (`x-none`) and `i` for an irregular grandfathered tag.
    pub fn primary(&self) -> &str {
        self.text.split('-').next().unwrap_or("")
    }

    /// The script subtag in title case (`Latn` of `sr-Latn-RS`), if the tag has one.
    pub fn script(&self) -> Option<&str> {
        part(&self.text, self.script)
    }

    /// The region subtag in upper case (`RS` of `sr-Latn-RS`, `419` of `es-419`), if the tag has one.
    pub fn region(&self) -> Option<&str> {
        part(&self.text, self.region)
    }
}

impl fmt::Display for Tag {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text)
    }
}

fn part(text: &str, at: Option<(u8, u8)>) -> Option<&str> {
    let (start, end) = at?;
    text.get(usize::from(start)..usize::from(end))
}
