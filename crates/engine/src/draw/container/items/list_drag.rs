//! What a drag of shapes on a page asks of the classifier lists, read once for the drag: the shapes that may join one (as the move applies it), and the moves the engine refuses whole.

use super::Pen;
use super::band_below;
use super::list_mover::ListMover;

/// What a drag of shapes on a page asks of the classifier lists, read once for the drag: the shapes that may join one (as the move applies it), and the moves the engine
/// refuses whole.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ListDrag {
    pub movers: Vec<ListMover>,
    pub(super) pens: Vec<Pen>,
    pub(super) guarded: bool,
}

impl ListDrag {
    /// Whether the move by `delta` (paper inches) is one the engine refuses whole, so that no shape joins: a shape named has a pin a `GUARD` holds, or a member of a locked container or
    /// list would leave it.
    pub fn refused_at(&self, delta: (f64, f64)) -> bool {
        self.guarded
            || self.pens.iter().any(|pen| {
                let (dx, dy) = pen.lock.hold(delta).0;
                let to = (pen.middle.0 + dx, pen.middle.1 + dy);
                !pen.inside.contains(to) && band_below(&pen.inside, pen.band, to).is_none()
            })
    }
}
