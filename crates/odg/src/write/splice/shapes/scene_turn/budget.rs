//! What is left of `scene_in::MOST_WORK`.

use crate::write::splice::shapes::scene_turn::Unfit;

/// What is left of `scene_in::MOST_WORK`.
pub(super) struct Budget(pub(super) usize);

impl Budget {
    /// Takes `n` of the work, or says the scene costs too much.
    pub(super) fn take(&mut self, n: usize) -> Result<(), Unfit> {
        self.0 = self.0.checked_sub(n).ok_or(Unfit::Unreadable)?;
        Ok(())
    }
}
