//! The words the open text box marks, as the tests read them, behind the `test-support` feature.

use std::ops::Range;

use egui::Rect;

use crate::app::DiacraftApp;
use crate::window::proof::word_rects;

impl DiacraftApp {
    /// The words the open box marks, each with a box round it on the screen (two for a word on two rows), as the last frame had them. Empty when no box is open or none
    /// has been drawn.
    pub fn edited_text_marks(&self) -> Vec<(String, Rect)> {
        let Some(editing) = self.ui.edit.text.as_ref() else { return Vec::new() };
        let Some(shown) = editing.shown.as_ref() else { return Vec::new() };
        let at = shown.at.to_vec2();
        let boxes = |chars: &Range<usize>| word_rects(&shown.galley, chars).into_iter().map(move |rect| rect.translate(at));
        editing.proof.shown().flat_map(|mark| boxes(&mark.chars).map(|rect| (mark.word.clone(), rect))).collect()
    }
}
