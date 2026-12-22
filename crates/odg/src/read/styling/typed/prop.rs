//! A style property: its text as written and what it reads as.

use super::super::styles::P;
use crate::read::Reader;
use crate::read::styling::typed::Typed;

/// A style property: its text as written and what it reads as.
#[derive(Debug)]
pub(crate) struct Prop {
    pub text: String,
    pub typed: Typed,
}

impl Prop {
    /// The property `p` with the value `text`, read once.
    pub(crate) fn read(r: &mut Reader, p: P, text: &str) -> Prop {
        Prop { typed: Typed::of(r, p, text), text: text.to_owned() }
    }
}
