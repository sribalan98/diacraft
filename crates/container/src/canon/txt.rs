//! Text as it compares: a plain element's text as it is, and a paragraph's as **one string** as long as the text and no longer: one space for a run of one, and a counted run (`text:s` with a count past what is worth writing out) as `RUN_OPEN`, the count and `RUN_CLOSE`.

use std::borrow::Cow;

use super::Hash;

/// Text as it compares: a plain element's text as it is, and a paragraph's as **one string** as long as the text and no longer: one space for
/// a run of one, and a counted run (`text:s` with a count past what is worth writing out) as `RUN_OPEN`, the count and `RUN_CLOSE`.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Txt<'a> {
    Plain(Cow<'a, str>),
    Para(String),
}

impl Txt<'_> {
    pub(super) fn hash(&self) -> u64 {
        let mut h = Hash::new(b'T');
        match self {
            Txt::Plain(s) => {
                h.byte(0);
                h.str(s);
            }
            Txt::Para(s) => {
                h.byte(1);
                h.str(s);
            }
        }
        h.finish()
    }

    pub(super) fn len(&self) -> usize {
        match self {
            Txt::Plain(s) => s.len(),
            Txt::Para(s) => s.len(),
        }
    }
}
