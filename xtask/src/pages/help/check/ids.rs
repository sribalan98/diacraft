//! Which topic an id names: its own, or the one that lists it in `aliases`.

use diacraft_help::Topic;
use std::collections::BTreeMap;

/// Which topic an id names: its own, or the one that lists it in `aliases`.
pub(super) struct Ids<'a> {
    pub(super) topics: &'a [(String, Topic)],
    pub(super) by_id: &'a BTreeMap<String, usize>,
    pub(super) aliases: BTreeMap<String, usize>,
}

impl Ids<'_> {
    pub(super) fn find(&self, id: &str) -> Option<&(String, Topic)> {
        self.by_id.get(id).or_else(|| self.aliases.get(id)).and_then(|&i| self.topics.get(i))
    }
}
