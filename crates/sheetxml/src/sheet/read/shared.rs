//! The units a sharing reader has met, by the key of each: at most [`BUCKET_MAX`](crate::model::BUCKET_MAX) different units under one key.

use std::sync::Arc;

use diacraft_doc::Section;

use super::{SharedSheet, Units};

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

impl Shared {
    /// A table whose keys are held to `key_mask`.
    pub(crate) fn with_key_mask(key_mask: u64) -> Shared {
        Shared { sections: Units::default(), sheets: Units::default(), key_mask, pointers: Vec::new(), scratch: Vec::new() }
    }
}

impl Default for Shared {
    fn default() -> Shared {
        Shared::with_key_mask(u64::MAX)
    }
}
