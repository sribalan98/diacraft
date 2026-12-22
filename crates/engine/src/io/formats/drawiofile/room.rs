//! The part of an import reservation left after the live input. The model and the routing snapshots share allocations. The evaluator's existing
//! byte charges share what these versions leave, including when two readers are alive at once. The model is counted at the engine's recalc and route
//! boundaries and before adoption. Inactive reader-index entries keep their existing cache cap. Route, jump and label work vectors and allocator overhead
//! have no separate charge here. These are accounting limits, not a measurement of process memory. [`Room::finish_fits`] looks for the evaluator's room before any page is worked out, from an estimate
//! of its memo that is kept under what it holds; the charges above are what refuse the rest, as the evaluator takes it.

mod live;
mod snapshot;

pub(crate) use snapshot::Snapshot;

pub(crate) use live::observe;

use live::Live;
use std::cell::RefCell;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use diacraft_calc::ScratchAllowance;
use diacraft_doc::Document;
use diacraft_sheetxml::model::{grown, held_bytes_of};

thread_local! {
    static CURRENT: RefCell<Option<Arc<Room>>> = const { RefCell::new(None) };
}

/// What the read may give its evaluators while the import is being finished.
#[derive(Debug)]
pub(crate) struct Room(Mutex<Live>);

impl Room {
    pub(crate) fn new(doc: &Document, limit: u64) -> Option<Arc<Self>> {
        let model = held_bytes_of([doc], limit);
        (model <= limit).then(|| {
            Arc::new(Self(Mutex::new(Live { limit, current: doc.clone(), snapshots: Vec::new(), model, exact: true, scratch: 0, refused: false })))
        })
    }

    fn lock(&self) -> MutexGuard<'_, Live> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(crate) fn enter<T>(self: &Arc<Self>, run: impl FnOnce() -> T) -> T {
        struct Restore(Option<Arc<Room>>);
        impl Drop for Restore {
            fn drop(&mut self) {
                CURRENT.with(|slot| *slot.borrow_mut() = self.0.take());
            }
        }
        let _restore = Restore(CURRENT.with(|slot| slot.replace(Some(Arc::clone(self)))));
        diacraft_calc::with_scratch_allowance(self.clone(), run)
    }

    /// Whether the working out of the drawing's biggest page could hold its memo beside the model, found before any page is worked out
    /// (`diacraft_calc::commit_scratch_estimate`): the pages are worked out one after another, each commit lets go what it held, so the finish needs the model and the most one page
    /// asks. The estimate is under what the commit holds, so a drawing this refuses is one the finish would have refused half way, and one it lets by is held to the room as the
    /// evaluator's own charges are.
    pub(crate) fn finish_fits(&self, doc: &Document) -> bool {
        let most = doc.pages.iter().map(|page| diacraft_calc::commit_scratch_estimate(doc, diacraft_calc::Scope::Page(page.id))).max().unwrap_or(0);
        let live = self.lock();
        scratch_room(live.limit, live.scratch, most).is_some_and(|(_, model_limit)| live.model <= model_limit)
    }

    pub(crate) fn accepted(&self, doc: &Document) -> bool {
        let mut live = self.lock();
        live.observe(doc);
        !live.refused
    }
}

impl ScratchAllowance for Room {
    fn try_hold(&self, bytes: u64) -> bool {
        let mut live = self.lock();
        if let Some(next) = live.admitted_scratch(bytes) {
            live.scratch = next;
            true
        } else {
            live.refused = true;
            false
        }
    }

    fn release(&self, bytes: u64) {
        let mut live = self.lock();
        live.scratch = live.scratch.saturating_sub(bytes);
    }
}

/// A proposed additional hold and what it would leave for all live model versions. Neither an overflowing sum nor a short allowance fits.
fn scratch_room(limit: u64, held: u64, additional: u64) -> Option<(u64, u64)> {
    let scratch = held.checked_add(additional)?;
    Some((scratch, limit.checked_sub(scratch)?))
}

pub(crate) fn snapshot(doc: &Document) -> Option<Snapshot> {
    CURRENT.with_borrow(|room| {
        let room = room.as_ref()?;
        let mut live = room.lock();
        let added = grown(&live.current, doc, u64::MAX).bytes;
        live.model = live.model.saturating_add(added);
        live.exact &= added == 0;
        live.snapshots.push(doc.clone());
        if live.admitted_scratch(0).is_none() {
            live.refused = true;
        }
        Some(Snapshot(Arc::clone(room)))
    })
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/formats/drawiofile/room/probes.rs"]
pub(crate) mod probes;

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/formats/drawiofile/room/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../../kani-tests/crates/engine/src/io/formats/drawiofile/room/kani_proofs.rs"]
mod kani_proofs;
