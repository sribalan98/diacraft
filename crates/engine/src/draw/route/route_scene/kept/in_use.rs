//! For as long as it lives, the routings made on this thread use the scenes of the session it was made for.

use std::sync::Arc;

use diacraft_doc::Document;

use super::{CURRENT, Current, KeptScenes};
use crate::threads::Replaced;

/// For as long as it lives, the routings made on this thread use the scenes of the session it was made for. One inside another (a command that runs a command) leaves the outer one's in place
/// when it ends.
pub(crate) struct InUse {
    _replaced: Replaced<Current>,
}

impl InUse {
    #[cfg_attr(not(test), expect(dead_code, reason = "read by the scene's tests"))]
    pub(crate) fn enter(kept: &KeptScenes) -> InUse {
        InUse { _replaced: Replaced::enter(&CURRENT, Some((Arc::clone(&kept.0), None))) }
    }

    /// [`InUse::enter`] for an edit that began with the drawing `base`: the scenes kept are put right with it and report nothing of it, and a scene the edit makes is read from it
    /// first, so that what the scenes report at the end of the edit is what the edit changed.
    pub(crate) fn based(kept: &KeptScenes, base: &Arc<Document>) -> InUse {
        kept.sync(base);
        InUse { _replaced: Replaced::enter(&CURRENT, Some((Arc::clone(&kept.0), Some(Arc::clone(base))))) }
    }
}
