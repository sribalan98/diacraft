//! While one is held, [`Cx::note`](crate::cells::read::Cx::note) notes nothing but a frame that ran out of work.

use std::cell::Cell;

/// While one is held, [`Cx::note`](crate::cells::read::Cx::note) notes nothing but a frame that ran out of work. Dropped, even by a panic that unwinds, it lets the notes through again.
pub(crate) struct Quiet<'q>(pub(super) &'q Cell<u32>);

impl Drop for Quiet<'_> {
    fn drop(&mut self) {
        self.0.set(self.0.get().saturating_sub(1));
    }
}
