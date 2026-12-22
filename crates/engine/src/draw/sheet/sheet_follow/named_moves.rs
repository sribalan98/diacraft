//! The named rows of a section whose number is their place that take another place: by the row's name and by its old place.

use std::collections::HashMap;
use std::sync::Arc;

use super::Fate;

/// The named rows of a section whose number is their place that take another place: by the row's name and by its old place.
#[derive(Clone, Debug, Default)]
pub(in crate::draw) struct NamedMoves {
    pub by_name: HashMap<Arc<str>, Fate>,
    pub by_place: HashMap<u32, Fate>,
}

impl NamedMoves {
    /// Whether no named row takes another place.
    pub(in crate::draw) fn is_empty(&self) -> bool {
        self.by_name.is_empty()
    }
}
