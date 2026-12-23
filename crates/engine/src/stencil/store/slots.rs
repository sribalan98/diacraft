//! The slots of [`Fetched`](super::Fetched), and the order the stencils were asked for in.

use std::collections::{HashMap, VecDeque};

use super::Slot;

/// The slots of [`Fetched`](super::Fetched), and the order the stencils were asked for in.
#[derive(Debug, Default)]
pub(super) struct Slots {
    pub(super) slots: HashMap<&'static str, Slot>,
    /// The stencils whose slot is [`Slot::Wanted`], in the order they were asked for.
    pub(super) queue: VecDeque<&'static str>,
}

impl Slots {
    /// The stencil `id` is wanted now, unless it is already: asked for again, or fetched again after a failure.
    pub(super) fn want(&mut self, id: &'static str) {
        if matches!(self.slots.get(id), Some(Slot::Wanted | Slot::Fetching | Slot::Ready(_) | Slot::Bytes(_))) {
            return;
        }
        self.slots.insert(id, Slot::Wanted);
        self.queue.push_back(id);
    }
}
