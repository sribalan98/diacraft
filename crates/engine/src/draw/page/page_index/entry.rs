//! The facts kept of one chunk of a shape list: the chunk they are of, the depth it was read at, and what its allocations cost.

use std::sync::{Arc, Weak};

use diacraft_doc::{MAX_SHAPE_DEPTH, Shape};
use diacraft_sheetxml::model::cost::law_bytes;

use super::Charge;
use super::Facts;

#[derive(Debug)]
pub(super) struct Entry {
    /// The chunk the facts are of: held so that its allocation is not given to another chunk, and is not changed in place.
    pub(super) chunk: Weak<Vec<Arc<Shape>>>,
    /// The depth the chunk stood at when it was read: 1 for a chunk of a page's or a master's own list.
    pub(super) depth: usize,
    pub(super) facts: Arc<Facts>,
}

impl Entry {
    /// The facts allocation and the chunk header the weak pointer can keep alive after the shapes go. Each has two reference counts.
    /// A nonempty master list has its own allocation. The entry itself is in the hash table.
    pub(super) fn allocation_bytes(&self) -> u64 {
        const COUNTS: usize = 2 * size_of::<usize>();
        const FIXED: usize = law_bytes(COUNTS + size_of::<Facts>()) + law_bytes(COUNTS + size_of::<Vec<Arc<Shape>>>());
        let masters = &*self.facts.masters;
        let extra = if masters.is_empty() { 0 } else { law_bytes(std::mem::size_of_val(masters)) };
        let names = &*self.facts.names;
        let marks = if names.is_empty() { 0 } else { law_bytes(std::mem::size_of_val(names)) };
        let inner = &*self.facts.inner;
        let held = if inner.is_empty() { 0 } else { law_bytes(std::mem::size_of_val(inner)) };
        (FIXED as u64).saturating_add(extra as u64).saturating_add(marks as u64).saturating_add(held as u64)
    }

    /// Pruning releases the allocations behind a dead entry and retains the table itself.
    pub(super) fn retain_for(&self, charge: Option<&mut Charge>) -> bool {
        let alive = self.chunk.strong_count() > 0;
        if !alive && let Some(charge) = charge {
            charge.entries = charge.entries.saturating_sub(self.allocation_bytes());
        }
        alive
    }

    /// Whether the figures are what a walk of the chunk finds where it stands `depth` deep.
    pub(super) fn stands_at(&self, depth: usize) -> bool {
        self.depth == depth || (!self.facts.cut && depth.saturating_add(self.facts.levels) <= MAX_SHAPE_DEPTH.saturating_add(1))
    }
}
