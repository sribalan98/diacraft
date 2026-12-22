//! What dropping documents frees: [`Released::release`] lets go of the references one document holds, and says the bytes that this freed on top of what the ones before it did.

use diacraft_doc::Document;

use super::{Way, Weigh};

/// What letting go of a document freed: its bytes, and how many of them are characters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Freed {
    pub bytes: u64,
    pub chars: u64,
}

/// What dropping documents frees: [`Released::release`] lets go of the references one document holds, and says the bytes that this freed on top of what the ones before it did.
/// An allocation that another document, or another holder, still holds is not freed. **The documents are not changed**, so a count made here is of what the session holds once
/// they are dropped, and a plan of which to drop is made before any is.
pub struct Released {
    w: Weigh,
}

impl Released {
    /// A release that has let go of nothing.
    pub fn new() -> Released {
        Released { w: Weigh::new(Way::Released, u64::MAX) }
    }

    /// Lets go of what `doc` holds, and gives what this freed: the bytes, and how many are characters. A document is to be let go of once.
    pub fn release(&mut self, doc: &Document) -> Freed {
        let (before, chars) = (self.w.total, self.w.chars);
        self.w.document(doc, None);
        Freed { bytes: self.w.total.saturating_sub(before), chars: self.w.chars.saturating_sub(chars) }
    }
}

impl Default for Released {
    fn default() -> Self {
        Released::new()
    }
}
