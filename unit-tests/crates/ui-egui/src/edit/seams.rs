//! The reader of pages a test gave the edit state, where connectors' handles and an edit's outlines show, and what the tests ask of its work,
//! behind the `test-support` feature.

use egui::Pos2;

use crate::app::DiacraftApp;

use super::EditState;

impl EditState {
    /// Gives the drag's snap another reader of pages (a test's).
    pub(crate) fn set_reader(&mut self, reader: crate::canvas::snap_reader::SnapReader) {
        self.reader = reader;
        self.reader_given = true;
    }

    /// Whether the caller gave the drag's snap its reader of pages.
    pub(crate) fn reader_given(&self) -> bool {
        self.reader_given
    }
}

impl DiacraftApp {
    /// The screen point of the begin or the end of connector `id` as the last frame drew the page: where a handle is to be taken hold of.
    pub fn connector_end_point(&self, id: u32, end: bool) -> Option<Pos2> {
        let cx = self.cx_of(self.ui.page?)?;
        let (begin, last) = self.ui.edit.scene.as_ref()?.get(id)?.ends?;
        Some(cx.screen_at(if end { last } else { begin }))
    }

    /// Whether the outlines of what an edit made are still painted, until the picture of the new revision is on the screen (for a test).
    pub fn shows_edit_outline(&self) -> bool {
        self.ui.edit.after.is_some()
    }
}
