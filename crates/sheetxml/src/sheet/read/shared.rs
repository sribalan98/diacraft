//! The units a sharing reader has met, by the key of each: at most [`BUCKET_MAX`](crate::model::BUCKET_MAX) different units under one key.

use std::sync::Arc;

use diacraft_doc::{Section, Sheet};

use super::{SheetReader, Units};
use crate::model::{Twins, byvalue};

/// The units a sharing reader has met, by the key of each: at most [`BUCKET_MAX`](crate::model::BUCKET_MAX) different units under one key.
///
/// **The table keeps its entries out of the model's way**: every entry of it is in one of a few arrays that grow by doubling, and no entry is an
/// allocation of its own. A list of units under a key, and the pointers of a sheet's sections, made as small allocations between the shapes' own, would leave holes between the model's
/// objects when the table is dropped at the end of the read, and a drawing of distinct shapes read with such a table is edited half again as slowly as the same read without it
/// (the model is the same size, and the work of the calculation is the same: the objects are farther apart).
pub(crate) struct Shared {
    pub(super) sections: Units<Arc<Section>>,
    pub(super) sheets: Units<SharedSheet>,
    /// What the key of a unit is held to: all of it, unless a test makes every key agree.
    pub(super) key_mask: u64,
    /// The addresses of the sections of every sheet in the table, one after the other: a [`SharedSheet`] names its own.
    pub(super) pointers: Vec<usize>,
    /// The addresses of the sections of the sheet in hand, to be compared with the table's and, if it is entered, taken into `pointers`.
    pub(super) scratch: Vec<usize>,
}

/// A sheet a sharing reader has met, and where in [`Shared`]'s `pointers` the sections it holds are, each by the address of its allocation.
pub(super) struct SharedSheet {
    pub(super) sheet: Arc<Sheet>,
    pub(super) start: usize,
    pub(super) len: usize,
}

/// How many units a sharing reader had met at a moment ([`SheetReader::units_met`]).
#[derive(Clone, Copy, Default)]
pub struct UnitsMet {
    sections: usize,
    sheets: usize,
}

impl Shared {
    /// A table whose keys are held to `key_mask`.
    pub(crate) fn with_key_mask(key_mask: u64) -> Shared {
        Shared { sections: Units::default(), sheets: Units::default(), key_mask, pointers: Vec::new(), scratch: Vec::new() }
    }
}

impl SheetReader {
    /// How many units the reader has met, for [`SheetReader::hold_twins`] to begin at.
    #[must_use]
    pub fn units_met(&self) -> UnitsMet {
        self.shared.as_ref().map(|shared| UnitsMet { sections: shared.sections.len(), sheets: shared.sheets.len() }).unwrap_or_default()
    }

    /// **Holds each of `twins` in the place of the unit it stands for**, of the units met since `since`: what the caller let go of is then held by no one, and a later unit that is equal to one of
    /// them is the twin. No charge moves: what the units cost the budget is what they cost a read that has no twins.
    pub fn hold_twins(&mut self, since: UnitsMet, twins: &Twins) {
        let Some(shared) = self.shared.as_mut() else { return };
        for section in shared.sections.since(since.sections) {
            if let Some(twin) = twins.sections.get(&Arc::as_ptr(section).addr()) {
                *section = Arc::clone(twin);
            }
        }
        // A sheet is found by the addresses of its sections, so one that is replaced is entered again under the key it has now.
        let mut moved = Vec::new();
        for held in shared.sheets.since(since.sheets) {
            let Some(twin) = twins.sheets.get(&Arc::as_ptr(&held.sheet).addr()) else { continue };
            held.sheet = Arc::clone(twin);
            let places = held.start.checked_add(held.len).and_then(|end| shared.pointers.get_mut(held.start..end)).unwrap_or_default();
            for (place, section) in places.iter_mut().zip(&twin.sections) {
                *place = Arc::as_ptr(section).addr();
            }
            let key = byvalue::sheet_key(twin, places) & shared.key_mask;
            moved.push((key, SharedSheet { sheet: Arc::clone(twin), start: held.start, len: held.len }));
        }
        for (key, held) in moved {
            if shared.sheets.has_room(key) {
                shared.sheets.enter(key, held);
            }
        }
    }
}

impl Default for Shared {
    fn default() -> Shared {
        Shared::with_key_mask(u64::MAX)
    }
}
