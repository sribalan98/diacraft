//! For as long as it lives, the routings made on this thread use the scenes of the session it was made for.

use std::sync::Arc;

use diacraft_doc::Document;

use super::{CURRENT, Current, KeptScenes};

/// For as long as it lives, the routings made on this thread use the scenes of the session it was made for. One inside another (a command that runs a command) leaves the outer one's in place
/// when it ends.
pub(crate) struct InUse {
    previous: Option<Current>,
}

impl InUse {
    #[cfg_attr(not(test), expect(dead_code, reason = "read by the scene's tests"))]
    pub(crate) fn enter(kept: &KeptScenes) -> InUse {
        InUse { previous: CURRENT.with(|current| current.replace(Some((Arc::clone(&kept.0), None)))) }
    }

    /// [`InUse::enter`] for an edit that began with the drawing `base`: the scenes kept are put right with it and report nothing of it, and a scene the edit makes is read from it
    /// first, so that what the scenes report at the end of the edit is what the edit changed.
    pub(crate) fn based(kept: &KeptScenes, base: &Arc<Document>) -> InUse {
        kept.sync(base);
        InUse { previous: CURRENT.with(|current| current.replace(Some((Arc::clone(&kept.0), Some(Arc::clone(base)))))) }
    }
}

impl Drop for InUse {
    fn drop(&mut self) {
        let previous = self.previous.take();
        CURRENT.with(|current| *current.borrow_mut() = previous);
    }
}
