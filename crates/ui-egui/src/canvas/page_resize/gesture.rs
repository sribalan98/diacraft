//! A paper resize under way: the drawing, window, page and edges it began on, and the view it keeps to the end.

use egui::{Pos2, Rect};

use crate::canvas::view::View;
use crate::window::drawing_views::ViewId;

use super::Dimensions;
use super::edges::Edges;

#[derive(Clone, Copy)]
pub(super) struct Gesture {
    pub(super) drawing: u64,
    /// The window of the drawing it began in: another window in front cancels it.
    pub(super) window: ViewId,
    pub(super) revision: u64,
    pub(super) page: u32,
    pub(super) edges: Edges,
    // Use this view through the drag, so a change of window or paint does not change the paper delta.
    pub(super) view: View,
    pub(super) area: Rect,
    pub(super) initial: (f64, f64),
    pub(super) start: (f64, f64),
    pub(super) last: Pos2,
    pub(super) cancelled: bool,
}

impl Gesture {
    pub(super) fn dimensions(self) -> Dimensions {
        let at = self.view.to_page(self.area, self.last);
        self.edges.changed(self.initial, (at.0 - self.start.0, at.1 - self.start.1))
    }
}
