//! The index a session keeps: shared with the thread that is editing for the time of an edit.

use std::sync::{Arc, Mutex, PoisonError};

use super::PageIndex;

/// The index a session keeps: shared with the thread that is editing for the time of an edit.
#[derive(Debug)]
pub(crate) struct KeptPageIndex(pub(super) Arc<Mutex<PageIndex>>);

impl KeptPageIndex {
    pub(crate) fn held_bytes(&self) -> u64 {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).charge.as_ref().map_or(0, |c| c.hold.bytes())
    }

    /// Lets the index go: the drawing it was made for is replaced.
    pub(crate) fn clear(&self) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = PageIndex::kept();
    }
}

impl Default for KeptPageIndex {
    fn default() -> Self {
        Self(Arc::new(Mutex::new(PageIndex::kept())))
    }
}
