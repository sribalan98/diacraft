//! What the backstage's tests ask that needs nothing private to a backstage file: how many samples have their tile's picture drawn.

use crate::app::DiacraftApp;

impl DiacraftApp {
    /// How many samples have had their tile's picture drawn.
    pub fn sample_pictures_kept(&self) -> usize {
        self.ui.new_page.samples.pictures_kept()
    }
}
