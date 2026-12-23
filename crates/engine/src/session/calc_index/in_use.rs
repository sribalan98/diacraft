//! For as long as it lives, the commits made on this thread use the index of the session it was made for.

use super::{CURRENT, KeptIndex};
use crate::threads::Replaced;
use diacraft_calc::ReaderIndex;
use std::sync::{Arc, Mutex};

/// For as long as it lives, the commits made on this thread use the index of the session it was made for. One inside another (a command that runs
/// a command) leaves the outer one's in place when it ends.
pub(crate) struct InUse {
    _replaced: Replaced<Arc<Mutex<ReaderIndex>>>,
}

impl InUse {
    pub(crate) fn enter(kept: &KeptIndex) -> InUse {
        InUse { _replaced: Replaced::enter(&CURRENT, Some(Arc::clone(&kept.0))) }
    }
}
