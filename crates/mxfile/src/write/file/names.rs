//! The property names of one wrapper as they are taken: what is taken, and for each base the number to try next, so that a wrapper of one name many times over is not looked through again for each.

use std::collections::{HashMap, HashSet};

use super::{clean_name, free_name};

/// The property names of one wrapper as they are taken: what is taken, and for each base the number to try next, so that a wrapper of one name many times over is
/// not looked through again for each.
#[derive(Default)]
pub(super) struct Names {
    taken: HashSet<String>,
    next: HashMap<String, usize>,
}

impl Names {
    pub(super) fn take(&mut self, name: &str) -> String {
        let base = clean_name(name);
        let from = self.next.get(&base).copied().unwrap_or(2);
        let (held, next) = free_name(&base, from, |name| self.taken.contains(name), self.taken.len());
        self.next.insert(base, next);
        self.taken.insert(held.clone());
        held
    }
}
