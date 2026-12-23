//! What the feature tests ask that needs nothing private to a feature's file: the Data Selector and Quick Import at work, who reads the
//! data files, the gallery's counts and the preview being made.

use std::sync::Arc;

use diacraft_engine::{FileWork, FilesRead};

use crate::app::DiacraftApp;

impl DiacraftApp {
    /// Whether the Data Selector or Quick Import waits for a chooser's answer, Quick Import is at work, or a data file is being read.
    pub fn importing_data_now(&self) -> bool {
        let data = &self.ui.data;
        data.selector.as_ref().is_some_and(|s| s.choosing()) || data.quick.as_ref().is_some_and(|q| q.working()) || data.reads.busy()
    }

    /// Reads the data files with `reader` in place of `FileWork::run`, beside the window's thread as the shipped window does: for a test that holds a read back, counts the reads or has one
    /// panic.
    #[must_use]
    pub fn with_data_reader(mut self, reader: impl Fn(FileWork) -> FilesRead + Send + Sync + 'static) -> DiacraftApp {
        self.ui.data.reads.reader = Some(Arc::new(reader));
        self
    }

    /// Whether a reader of data files was given by [`DiacraftApp::with_data_reader`].
    pub fn data_reader_is_set(&self) -> bool {
        self.ui.data.reads.reader.is_some()
    }

    /// Reads the data files where they are asked for, for a test that must not depend on when a thread finishes.
    #[must_use]
    pub fn with_inline_data_reads(mut self) -> DiacraftApp {
        self.ui.data.reads.inline = true;
        self
    }

    /// How many pictures of data graphic tiles are kept.
    pub fn data_graphic_pictures_kept(&self) -> usize {
        self.ui.data_graphics.pictures_kept()
    }

    /// How many styles the gallery has tried so far.
    pub fn data_graphic_styles_tried(&self) -> usize {
        self.ui.data_graphics.styles_tried()
    }

    /// Whether the Data Graphics gallery has pictures of tiles that it left for a later frame: for the tests, which wait for them.
    pub fn data_graphic_pictures_waiting(&self, ctx: &egui::Context) -> bool {
        self.ui.data_graphics.pictures_waiting(ctx)
    }

    /// Whether a preview is being made on a thread of its own and has not come: for the tests, which wait for it.
    pub fn previewing_now(&self) -> bool {
        self.ui.theme_preview.working()
    }
}
