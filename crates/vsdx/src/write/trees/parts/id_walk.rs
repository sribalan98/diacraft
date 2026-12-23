//! The search for a free relationship id.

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

/// The least `rId` past `n` that `has` does not know, which it is asked in lower case, as `Id`s are compared. `n` goes up to the number given, so that a walk goes up the numbers once, and
/// `tried` is told of each number. `None` only if the numbers run out.
pub(in crate::write) fn least_free_rid(n: &mut u32, has: impl Fn(&str) -> bool, tried: impl Fn(usize)) -> Option<String> {
    loop {
        *n = n.checked_add(1)?;
        tried(1);
        let id = format!("rId{n}");
        if !has(&id.to_ascii_lowercase()) {
            return Some(id);
        }
    }
}
