//! The preferred editing language of the person this program runs for, which a drawing that states no language is read in.
//!
//! The program that holds the person's settings sets it (through the session); a program with no profile leaves it unset, and such a drawing is then read in
//! `en-US`. It is one value for the whole program, as the person is one: the renderer, the formula measure and the commands read the same. It is never written into a
//! drawing: a new drawing states its own language.

use std::sync::{PoisonError, RwLock};

use super::{Tag, document_language};
use crate::Document;

static PREFERRED: RwLock<Option<Tag>> = RwLock::new(None);

/// Sets the preferred editing language; `None` for a program with no profile.
pub fn set_preferred_language(tag: Option<Tag>) {
    *PREFERRED.write().unwrap_or_else(PoisonError::into_inner) = tag;
}

/// The preferred editing language, if the program has one.
pub fn preferred_language() -> Option<Tag> {
    PREFERRED.read().unwrap_or_else(PoisonError::into_inner).clone()
}

/// The language `doc` is read in: what it states ([`document_language`]), else the person's preferred editing language, else `en-US`.
pub fn reading_language(doc: &Document) -> Tag {
    document_language(doc, preferred_language().as_ref())
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/doc/src/lang/preferred/tests.rs"]
mod tests;
