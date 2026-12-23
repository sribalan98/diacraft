//! A child that is not a keyed element, in the order written: comments are gone and adjacent text is one run.

use super::{Canon, Txt};

/// A child that is not a keyed element, in the order written: comments are gone and adjacent text is one run.
#[derive(Debug)]
pub(super) enum Item<'a> {
    El(Box<Canon<'a>>),
    Text(Txt<'a>, u64),
    Pi(&'a str, &'a str, u64),
}

impl Item<'_> {
    pub(super) fn hash(&self) -> u64 {
        match self {
            Item::El(c) => c.hash,
            Item::Text(_, h) | Item::Pi(_, _, h) => *h,
        }
    }
}
