//! What the window remembers of whether the operations can run: the engine's answers for the last selection it was asked about.

use std::cell::RefCell;

use diacraft_engine::draw::Op;

use super::{Held, Verdict};

/// What the window remembers of whether the operations can run: the engine's answers for the last selection it was asked about.
#[derive(Default)]
pub(crate) struct OpsState {
    held: RefCell<Option<Held>>,
}

impl OpsState {
    /// The answer for `op` for this drawing, revision, page and selection: the one kept, or what `ask` says (once; it is kept).
    pub(super) fn answer(&self, key: (u64, u64, u32), ids: &[u32], op: Op, ask: impl FnOnce() -> Verdict) -> Verdict {
        let (generation, revision, page) = key;
        if let Ok(held) = self.held.try_borrow()
            && let Some(held) = held.as_ref().filter(|h| h.is_for(generation, revision, page, ids))
            && let Some(known) = held.answers.get(slot(op)).and_then(Option::as_ref)
        {
            return known.clone();
        }
        let asked = ask();
        if let Ok(mut held) = self.held.try_borrow_mut() {
            let mut now = match held.take() {
                Some(h) if h.is_for(generation, revision, page, ids) => h,
                _ => Held { generation, revision, page, ids: ids.to_vec(), answers: Default::default() },
            };
            if let Some(place) = now.answers.get_mut(slot(op)) {
                *place = Some(asked.clone());
            }
            *held = Some(now);
        }
        asked
    }
}

/// Where an operation's answer is kept in [`Held::answers`].
const fn slot(op: Op) -> usize {
    match op {
        Op::Union => 0,
        Op::Combine => 1,
        Op::Fragment => 2,
        Op::Intersect => 3,
        Op::Subtract => 4,
        Op::Join => 5,
        Op::Trim => 6,
        Op::Offset => 7,
        Op::FitCurve => 8,
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/features/operations/ops_state/tests.rs"]
mod tests;
