//! The frame a connector's cells are measured in: its group's, or the page's.

use crate::model::drawing::groups::{self, Frame};
use crate::read::geom::Pt;

/// The frame a connector's cells are measured in: its group's, or the page's.
#[derive(Clone, Copy)]
pub(in crate::model) struct Space {
    pub(super) group: Option<Frame>,
    pub(super) origin: Pt,
    pub(super) height: f64,
}

impl Space {
    /// A place of the page (px) in the frame, in inches.
    pub(in crate::model) fn map(&self, p: Pt) -> (f64, f64) {
        match &self.group {
            Some(g) => groups::frame_point(g, p),
            None => groups::page_point(self.origin, self.height, p),
        }
    }
}
