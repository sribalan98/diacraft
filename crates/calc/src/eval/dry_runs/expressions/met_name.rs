//! A function name as the set of the names an expression calls holds it.

use std::cell::Cell;
use std::hash::{Hash, Hasher};

/// A function name in lower case, with each comparison of two names counted.
pub(super) struct MetName<'c> {
    pub(super) lower: String,
    pub(super) compared: &'c Cell<usize>,
}

impl PartialEq for MetName<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.compared.set(self.compared.get().saturating_add(1));
        self.lower == other.lower
    }
}

impl Eq for MetName<'_> {}

impl Hash for MetName<'_> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.lower.hash(state);
    }
}
