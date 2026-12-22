//! The gallery's counts as its tests read them, behind the `test-support` feature.

use super::DataGraphicsState;
use super::Made;

impl DataGraphicsState {
    /// How many pictures are kept.
    pub fn pictures_kept(&self) -> usize {
        self.pictures.len()
            + self.styles.values().filter(|m| matches!(m, Made::Picture(_))).count()
            + self.graphics.values().filter(|m| matches!(m, Made::Picture(_))).count()
    }

    /// How many styles have been tried for the gallery.
    pub fn styles_tried(&self) -> usize {
        self.styles.len()
    }
}
