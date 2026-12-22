//! For as long as it lives, the lanes a layout routes with are kept for this thread, and put back when it ends or panics.

use std::rc::Rc;

use super::LANES;
use crate::draw::obstacle_detour::Lanes;

/// For as long as it lives, the lanes a layout routes with are kept for this thread. Dropping it puts back the lanes it replaced, also while a panic unwinds.
pub(super) struct LanesScope(Option<(u32, Rc<Lanes>)>);

impl LanesScope {
    pub(super) fn enter(page: u32, lanes: Lanes) -> LanesScope {
        LanesScope(LANES.with(|held| held.replace(Some((page, Rc::new(lanes))))))
    }
}

impl Drop for LanesScope {
    fn drop(&mut self) {
        let held = self.0.take();
        LANES.with(|now| *now.borrow_mut() = held);
    }
}
