//! While it lives, the tiles of `given` are the ones the save's style writers find (`tiles::find`); the ones before it come back when it ends.

use crate::write::splice::styles::tiles::TILES;
use crate::write::splice::styles::tiles::Tile;

/// While it lives, the tiles of `given` are the ones the save's style writers find (`tiles::find`); the ones before it come back when it ends.
#[must_use]
pub(crate) struct InForce {
    pub(super) before: Vec<Tile>,
}

impl Drop for InForce {
    fn drop(&mut self) {
        let before = std::mem::take(&mut self.before);
        TILES.with(|t| {
            if let Ok(mut t) = t.try_borrow_mut() {
                *t = before;
            }
        });
    }
}
