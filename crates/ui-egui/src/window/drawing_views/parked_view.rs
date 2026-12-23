//! The state of a view that is not in front: the seven fields of [`UiState`] a view has of its own.

use std::collections::HashMap;
use std::sync::Arc;

use egui::Rect;

use crate::canvas::picture::{PictureSource, Pictures};
use crate::canvas::view::View;
use crate::edit::EditState;
use crate::state::{CanvasReport, UiState};

/// The state of a view that is not in front: the seven fields of [`UiState`] a view has of its own.
pub(crate) struct ParkedView {
    pub(super) page: Option<u32>,
    pub(super) views: HashMap<u32, View>,
    canvas_rect: Option<Rect>,
    tab_scrolled_to: Option<u32>,
    report: CanvasReport,
    pub(super) pictures: Pictures,
    pub(super) edit: EditState,
}

impl ParkedView {
    /// The state of a view opened from the one in front: the same page, the zoom and middle every page has there, nothing selected, and pictures of its own.
    pub(super) fn opened_like(ui: &UiState, source: &Arc<PictureSource>) -> ParkedView {
        ParkedView {
            page: ui.page,
            views: ui.views.clone(),
            canvas_rect: ui.canvas_rect,
            tab_scrolled_to: None,
            report: CanvasReport::default(),
            pictures: Pictures::from_source(Arc::clone(source)),
            edit: EditState::default(),
        }
    }

    /// Swaps this view's state with the window's seven fields.
    pub(super) fn swap_with(&mut self, ui: &mut UiState) {
        std::mem::swap(&mut ui.page, &mut self.page);
        std::mem::swap(&mut ui.views, &mut self.views);
        std::mem::swap(&mut ui.canvas_rect, &mut self.canvas_rect);
        std::mem::swap(&mut ui.tab_scrolled_to, &mut self.tab_scrolled_to);
        std::mem::swap(&mut ui.report, &mut self.report);
        std::mem::swap(&mut ui.pictures, &mut self.pictures);
        std::mem::swap(&mut ui.edit, &mut self.edit);
    }
}
