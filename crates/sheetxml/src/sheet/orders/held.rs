//! A list of the table, found by the slice of names it holds.

use std::borrow::Borrow;
use std::hash::{Hash, Hasher};
use std::sync::Arc;

use diacraft_doc::CellName;

/// A list of the table, found by the slice of names it holds.
pub(super) struct Held(pub(super) Arc<Vec<CellName>>);

impl Borrow<[CellName]> for Held {
    fn borrow(&self) -> &[CellName] {
        &self.0
    }
}

impl Hash for Held {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.0.as_slice().hash(state);
    }
}

impl PartialEq for Held {
    fn eq(&self, other: &Held) -> bool {
        self.0 == other.0
    }
}

impl Eq for Held {}
