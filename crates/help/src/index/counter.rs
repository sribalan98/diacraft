//! Counts words as they are added, until the budget of the whole index is spent.

use std::collections::HashMap;

use crate::fold::{Casing, fold, words};

/// Counts words as they are added, until the budget of the whole index is spent.
pub(super) struct Counter {
    pub(super) budget: usize,
    pub(super) truncated: bool,
}

impl Counter {
    /// Adds the words of `text` into `into`; false once the budget is spent (the rest of `text` is not read).
    pub(super) fn add(&mut self, into: &mut HashMap<String, u32>, text: &str, casing: Casing) -> bool {
        if self.budget == 0 {
            self.truncated = true;
            return false;
        }
        let folded = fold(text, casing);
        for word in words(&folded) {
            if self.budget == 0 {
                self.truncated = true;
                return false;
            }
            self.budget -= 1;
            *into.entry(word.to_owned()).or_insert(0) += 1;
        }
        true
    }
}
