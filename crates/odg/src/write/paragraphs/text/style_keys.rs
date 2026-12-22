//! The styles of one family that a part holds, by their attributes: the canonical key of a style to its place among the part's definitions.

use std::collections::HashMap;

/// The styles of one family that a part holds, by their attributes: the canonical key of a style to its place among the part's definitions. It reads as the map it holds
/// (`get`, `contains_key`, `len`), and **drops keys by one way only, [`StyleKeys::retain`], a walk of every key that counts the keys it goes over**. A save
/// pays for that walk at the end of the part (`Editor::count_index_walks`), so that a walk of the index for each edit in place, which is quadratic in the edits and is
/// otherwise uncharged, moves the steps of the save and is seen by the counted tests. Nothing walks it: a style edited where it stands is a miss
/// when the index is asked (`Editor::existing_style`).
#[derive(Default)]
pub(crate) struct StyleKeys {
    keys: HashMap<String, usize>,
    /// The keys the walks of [`StyleKeys::retain`] have gone over, in all.
    pub(super) walked: u64,
}

impl StyleKeys {
    pub(super) fn new(keys: HashMap<String, usize>) -> StyleKeys {
        StyleKeys { keys, walked: 0 }
    }

    /// Keeps the keys `keep` says yes to, and counts every key it asks about: the cost of the walk, whatever it keeps.
    #[cfg_attr(not(test), expect(dead_code, reason = "nothing walks the index; a walk that is put back is counted here"))]
    pub(super) fn retain(&mut self, mut keep: impl FnMut(&String, &mut usize) -> bool) {
        self.walked = self.walked.saturating_add(self.keys.len() as u64);
        self.keys.retain(|key, place| keep(key, place));
    }
}

impl std::ops::Deref for StyleKeys {
    type Target = HashMap<String, usize>;

    fn deref(&self) -> &HashMap<String, usize> {
        &self.keys
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/paragraphs/text/style_keys/tests.rs"]
mod tests;
