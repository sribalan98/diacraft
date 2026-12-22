//! The cells a walk gathers, each once and in the order found: a place in the list and one in the set that tells a cell met twice, charged together to the commit's memory as each is added.

use std::collections::HashSet;

use crate::eval::Evaluator;
use crate::propagate::affected::Reader;
use crate::rules::KEY_BYTES;

/// The cells a walk gathers, each once and in the order found: a place in the list and one in the set that tells a cell met twice, charged together to the commit's memory as each is added.
#[derive(Default)]
pub(crate) struct Gathered {
    pub(super) out: Vec<Reader>,
    seen: HashSet<Reader>,
}

impl Gathered {
    /// The cells gathered, in the order found.
    pub(crate) fn into_cells(self) -> Vec<Reader> {
        self.out
    }

    /// Adds `reader` unless it is held already. `false`, with nothing added, when the memory of the commit runs out: the walk ends.
    pub(crate) fn add(&mut self, ev: &mut Evaluator<'_, '_>, reader: Reader) -> bool {
        if self.seen.contains(&reader) {
            return true;
        }
        if !ev.ctx.hold_bytes(2 * KEY_BYTES) {
            return false;
        }
        self.seen.insert(reader.clone());
        self.out.push(reader);
        true
    }
}
