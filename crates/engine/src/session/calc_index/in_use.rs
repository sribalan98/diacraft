//! For as long as it lives, the commits made on this thread use the index of the session it was made for.

use super::{CURRENT, KeptIndex};
use diacraft_calc::ReaderIndex;
use std::sync::{Arc, Mutex};

/// For as long as it lives, the commits made on this thread use the index of the session it was made for. One inside another (a command that runs
/// a command) leaves the outer one's in place when it ends.
pub(crate) struct InUse {
    previous: Option<Arc<Mutex<ReaderIndex>>>,
}

impl InUse {
    pub(crate) fn enter(kept: &KeptIndex) -> InUse {
        InUse { previous: CURRENT.with(|current| current.replace(Some(Arc::clone(&kept.0)))) }
    }
}

impl Drop for InUse {
    fn drop(&mut self) {
        let previous = self.previous.take();
        CURRENT.with(|current| *current.borrow_mut() = previous);
    }
}
