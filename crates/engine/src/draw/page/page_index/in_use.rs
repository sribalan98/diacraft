//! For as long as it lives, the questions asked on this thread are answered by the index of the session it was made for.

use std::sync::{Arc, Mutex};

use super::{CURRENT, KeptPageIndex, PageIndex};
use crate::threads::Replaced;

/// For as long as it lives, the questions asked on this thread are answered by the index of the session it was made for. One inside another (a command that runs a command) leaves the
/// outer one's in place when it ends.
pub(crate) struct InUse {
    _replaced: Replaced<Arc<Mutex<PageIndex>>>,
}

impl InUse {
    pub(crate) fn enter(kept: &KeptPageIndex) -> InUse {
        InUse { _replaced: Replaced::enter(&CURRENT, Some(Arc::clone(&kept.0))) }
    }
}
