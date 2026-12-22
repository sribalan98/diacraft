//! The index a session keeps: shared with the thread that is editing for the time of an edit.

use diacraft_calc::ReaderIndex;
use std::sync::{Arc, Mutex, PoisonError};

/// The index a session keeps: shared with the thread that is editing for the time of an edit.
#[derive(Debug, Default)]
pub(crate) struct KeptIndex(pub(super) Arc<Mutex<ReaderIndex>>);

impl KeptIndex {
    /// What the index is charged, as accounted: what the session counts of it ([`ReaderIndex::held_bytes`]).
    pub(crate) fn held_bytes(&self) -> u64 {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).held_bytes()
    }

    /// Lets the index go: the drawing it was made for is replaced.
    pub(crate) fn clear(&self) {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).clear();
    }
}
