//! What the classification of one sheet found: the entries it puts in the graph (each with where a walk of the page finds it, which orders the readers of a cell), and what they are charged to the budget, as accounted.

use crate::eval::Evaluator;

use super::{Key, Reader};

/// What the classification of one sheet found: the entries it puts in the graph (each with where a walk of the page finds it, which orders the readers
/// of a cell), and what they are charged to the budget, as accounted.
#[derive(Debug, Default)]
pub(crate) struct Found {
    /// The readers of a cell through a qualified reference, a frame function or a `Connect` row.
    pub(crate) cross: Vec<(Key, Reader, u64)>,
    /// The readers of cells their text does not name.
    pub(crate) dynamic: Vec<(Reader, u64)>,
    /// The readers with a qualified reference that finds no sheet, each with the `ID` its reference names when it is a plain `Sheet.<id>` of the page
    /// (and `None` for any other spelling, which a shape taken out may have answered), and whether it is a plain `Sheet.<id>` read for an instance, which a
    /// shape added to the page does not answer ([`through_members`](crate::propagate::affected::through_members)).
    pub(crate) dangling: Vec<(Reader, u64, Option<u32>, bool)>,
    /// What the entries are charged.
    pub(crate) bytes: u64,
}

impl Found {
    /// Charges `n` bytes to the budget, to be held with what this found. `false`, and nothing charged, when the memory of the budget runs out.
    pub(crate) fn charge(&mut self, ev: &mut Evaluator<'_, '_>, n: u64) -> bool {
        if ev.ctx.hold_bytes(n) {
            self.bytes = self.bytes.saturating_add(n);
            true
        } else {
            false
        }
    }
}
