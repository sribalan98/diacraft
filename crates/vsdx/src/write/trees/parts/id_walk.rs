//! The `rId` numbers of a relationships part, walked up once however many ids are taken (see `RelsTree::id_walk`).

use std::collections::HashSet;

/// The `rId` numbers of a relationships part, walked up once however many ids are taken (see `RelsTree::id_walk`).
pub(in crate::write) struct IdWalk {
    pub(super) used: HashSet<String>,
    pub(super) n: u32,
}

impl IdWalk {
    /// The least `rId` not in use, which is then in use. `None` only if the numbers run out.
    pub(in crate::write) fn next(&mut self) -> Option<String> {
        loop {
            self.n = self.n.checked_add(1)?;
            let id = format!("rId{}", self.n);
            if self.used.insert(id.clone()) {
                return Some(id);
            }
        }
    }
}
