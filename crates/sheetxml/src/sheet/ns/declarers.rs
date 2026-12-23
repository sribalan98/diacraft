//! The open frames that declare one prefix, in the order they were made.

use std::cell::Cell;
use std::collections::VecDeque;

use super::Declarer;

/// The open frames that declare one prefix, in the order they were made. **The first is held in the table's own entry**, so that a prefix declared once costs
/// no list (which makes room for four at its first push): a part of millions of prefixes is millions of these.
///
/// The list of several is a double-ended one, so that the oldest frame is taken out for the price of the newest: a caller may hold elements beside each
/// other and close them first to last, and a vector would move every frame after each.
pub(super) enum Declarers {
    One(Declarer),
    Many(VecDeque<Declarer>),
}

impl Declarers {
    pub(super) fn push(&mut self, declarer: Declarer) {
        match self {
            Declarers::Many(list) => list.push_back(declarer),
            Declarers::One(_) => {
                let Declarers::One(first) = std::mem::replace(self, Declarers::Many(VecDeque::new())) else { return };
                *self = Declarers::Many(VecDeque::from([first, declarer]));
            }
        }
    }

    /// Takes out the frame of this `id`; whether none are left. The frames are in the order of their ids, so it is found by halves, and the gap is closed from
    /// the nearer end. `steps` counts the frames looked at and the frames moved: none is moved for the oldest or the newest, and a frame that closes in
    /// the middle of many is paid for by whoever holds the many.
    pub(super) fn remove(&mut self, id: u64, steps: &Cell<u64>) -> bool {
        match self {
            Declarers::One(only) => only.id == id,
            Declarers::Many(list) => {
                let count = |more: usize| steps.set(steps.get().saturating_add(u64::try_from(more).unwrap_or(u64::MAX)));
                let found = list.binary_search_by(|d| {
                    count(1);
                    d.id.cmp(&id)
                });
                if let Ok(at) = found {
                    list.remove(at);
                    count(at.min(list.len().saturating_sub(at)));
                }
                list.is_empty()
            }
        }
    }

    /// The frames, the latest first.
    pub(super) fn latest_first(&self) -> Box<dyn Iterator<Item = &Declarer> + '_> {
        match self {
            Declarers::One(only) => Box::new(std::iter::once(only)),
            Declarers::Many(list) => Box::new(list.iter().rev()),
        }
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/sheetxml/src/sheet/ns/declarers/probes.rs"]
mod probes;
