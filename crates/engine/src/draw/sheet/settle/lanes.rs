//! For as long as it lives, the lanes a layout routes with are kept for this thread, and put back when it ends or panics.

use std::rc::Rc;

use super::LANES;
use crate::draw::obstacle_detour::Lanes;
use crate::threads::Replaced;

/// For as long as it lives, the lanes a layout routes with are kept for this thread. Dropping it puts back the lanes it replaced, also while a panic unwinds.
pub(super) struct LanesScope {
    _replaced: Replaced<(u32, Rc<Lanes>)>,
}

impl LanesScope {
    pub(super) fn enter(page: u32, lanes: Lanes) -> LanesScope {
        LanesScope { _replaced: Replaced::enter(&LANES, Some((page, Rc::new(lanes)))) }
    }
}
