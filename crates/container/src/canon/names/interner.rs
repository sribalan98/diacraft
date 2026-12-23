//! The signatures of the definitions of both sides, one number for each different one, and which sides have it; and the names the signatures are written in.

use std::collections::HashMap;
use std::collections::hash_map::Entry;

use super::{ENTRY_BYTES, Stop};

/// The signatures of the definitions of both sides, one number for each different one, and which sides have it; and the names the signatures are written in.
pub(super) struct Interner {
    map: HashMap<Vec<u8>, usize>,
    pub(super) seen: Vec<[bool; 2]>,
    /// The names (a namespace, a local name) that the signatures hold, each as a number: a name is written once in a signature as four bytes, however long it is.
    pub(super) names: HashMap<String, u32>,
    /// What the map and the names hold, in bytes.
    pub(super) held: u64,
    /// The most a side's container may weigh ([`weight`]; [`MAX_NAMED_BYTES`]). What the map and the names hold is bounded by twice it for each side, since the weight is more than the
    /// signatures are, and is held to four times it besides, a bound that is never reached.
    pub(super) budget: u64,
}

impl Interner {
    pub(super) fn new(budget: u64) -> Interner {
        Interner { map: HashMap::new(), seen: Vec::new(), names: HashMap::new(), held: 0, budget }
    }

    /// The class of `signature`, which `side` holds: its number if the map has it, else a new one; none when it would pass the budget.
    pub(super) fn intern(&mut self, signature: Vec<u8>, side: usize) -> Result<usize, Stop> {
        // What a different signature holds: its bytes and the place the map keeps it in.
        let cost = (signature.len() as u64).saturating_add(ENTRY_BYTES);
        let next = self.map.len();
        let class = match self.map.entry(signature) {
            Entry::Occupied(known) => *known.get(),
            Entry::Vacant(free) => {
                let held = self.held.saturating_add(cost);
                if held > self.budget.saturating_mul(4) {
                    return Err(Stop);
                }
                free.insert(next);
                self.seen.push([false; 2]);
                self.held = held;
                next
            }
        };
        if let Some(slot) = self.seen.get_mut(class).and_then(|seen| seen.get_mut(side)) {
            *slot = true;
        }
        Ok(class)
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/container/src/canon/names/interner/tests.rs"]
mod tests;
