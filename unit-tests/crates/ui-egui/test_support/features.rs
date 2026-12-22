//! What the feature tests ask that needs nothing private to a feature's file: the Data Selector and Quick Import at work, the
//! gallery's counts and the preview being made.

use crate::app::DiacraftApp;

impl DiacraftApp {
    /// Whether the Data Selector or Quick Import waits for a chooser's answer, or Quick Import is at work.
    pub fn importing_data_now(&self) -> bool {
        let data = &self.ui.data;
        data.selector.as_ref().is_some_and(|s| s.choosing()) || data.quick.as_ref().is_some_and(|q| q.working())
    }

    /// How many pictures of data graphic tiles are kept.
    pub fn data_graphic_pictures_kept(&self) -> usize {
        self.ui.data_graphics.pictures_kept()
    }

    /// How many styles the gallery has tried so far.
    pub fn data_graphic_styles_tried(&self) -> usize {
        self.ui.data_graphics.styles_tried()
    }

    /// Whether a preview is being made on a thread of its own and has not come: for the tests, which wait for it.
    pub fn previewing_now(&self) -> bool {
        self.ui.theme_preview.working()
    }
}
