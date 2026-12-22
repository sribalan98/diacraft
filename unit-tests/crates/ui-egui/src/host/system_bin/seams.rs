//! What the bin's tests ask that reaches the bin's own state, behind the `test-support` feature: the file a question or warning is about, and whether a move is on its way.

use std::path::Path;

use crate::app::DiacraftApp;

impl DiacraftApp {
    /// The file the question is about, while it is on the screen.
    pub fn bin_question_file(&self) -> Option<&Path> {
        self.binning.asking.as_ref().map(|(path, _)| path.as_path())
    }

    /// The file the second question is about, while it is on the screen.
    pub fn bin_warning_file(&self) -> Option<&Path> {
        self.binning.warning.as_ref().map(|warning| warning.path.as_path())
    }

    /// Whether a file is on its way to the bin.
    pub fn binning_now(&self) -> bool {
        self.binning.moving.is_some()
    }
}
