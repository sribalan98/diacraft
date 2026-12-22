//! For as long as it lives, the questions asked on this thread are answered by the index of the session it was made for.

use std::sync::{Arc, Mutex};

use super::{CURRENT, KeptPageIndex, PageIndex};

/// For as long as it lives, the questions asked on this thread are answered by the index of the session it was made for. One inside another (a command that runs a command) leaves the
/// outer one's in place when it ends.
pub(crate) struct InUse {
    previous: Option<Arc<Mutex<PageIndex>>>,
}

impl InUse {
    pub(crate) fn enter(kept: &KeptPageIndex) -> InUse {
        InUse { previous: CURRENT.with(|current| current.replace(Some(Arc::clone(&kept.0)))) }
    }
}

impl Drop for InUse {
    fn drop(&mut self) {
        let previous = self.previous.take();
        CURRENT.with(|current| *current.borrow_mut() = previous);
    }
}
