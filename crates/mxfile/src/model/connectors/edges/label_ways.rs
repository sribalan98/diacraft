//! The paths a connector's label is placed along: the connector's own, and the vertex's when the label sits on a vertex.

use crate::model::connectors::labels::Way;
use crate::read::geom::{Geometry, Pt};

pub(super) struct LabelWays<'a> {
    pub(super) connector: Way<'a>,
    pub(super) vertex: Option<Way<'a>>,
}

impl LabelWays<'_> {
    /// The centre on the page, and its offset from the path the model actually holds (for edits and recalculation).
    pub(super) fn place(&self, g: &Geometry, vertex: bool, whole_px: bool) -> (Pt, Pt) {
        if !vertex {
            return (self.connector.place(g.x, g.y, g.offset, whole_px), g.offset);
        }
        let offset = Pt { x: g.offset.x + g.width * 0.5, y: g.offset.y + g.height * 0.5 };
        let Some(span) = &self.vertex else { return (self.connector.place(g.x, g.y, offset, whole_px), offset) };
        let at = span.place(g.x, g.y, offset, whole_px);
        let anchor = self.connector.place(g.x, g.y, Pt::default(), whole_px);
        (at, Pt { x: at.x - anchor.x, y: at.y - anchor.y })
    }
}
