//! What placing one leg looked at: the pieces of outline, each tried against a line or read for its corners.

use super::MAX_TRIED;

/// What placing one leg looked at: the pieces of outline, each tried against a line or read for its corners.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Work {
    pub(super) pieces: usize,
}

impl Work {
    /// Counts one piece more: `false` when that passes [`MAX_TRIED`].
    pub(super) fn charge(&mut self) -> bool {
        self.pieces = self.pieces.saturating_add(1);
        self.pieces <= MAX_TRIED
    }
}
