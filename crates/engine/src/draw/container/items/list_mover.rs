//! A shape of a drag that a classifier list may take: what the insertion bar is asked with.

use crate::draw::move_lock::MoveLock;

/// A shape of a drag that a classifier list may take: what the insertion bar is asked with.
#[derive(Clone, Debug, PartialEq)]
pub struct ListMover {
    pub id: u32,
    /// The middle of its box, in paper inches, as the drop measures it.
    pub middle: (f64, f64),
    /// The words of its `User.msvShapeCategories`.
    pub categories: Vec<String>,
    /// The axes of the move its locks hold: none for a copy-drag, whose copies no lock holds.
    pub lock: MoveLock,
}

impl ListMover {
    /// Where the move by `delta` (paper inches) takes the middle of the shape, as its move locks let it. `None` when they leave it where it is: it takes no part in the move, so no
    /// list takes it and no bar is shown for it.
    pub fn goes(&self, delta: (f64, f64)) -> Option<(f64, f64)> {
        let (dx, dy) = self.lock.hold(delta).0;
        let stays = self.lock.any() && dx == 0.0 && dy == 0.0;
        (!stays).then_some((self.middle.0 + dx, self.middle.1 + dy))
    }
}
