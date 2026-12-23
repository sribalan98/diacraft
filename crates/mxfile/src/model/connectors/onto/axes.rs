//! Where a connector's own frame lies: its line in the frame its cells are measured in ([`Line`](crate::model::connectors::edges::Line) and [`Space`](crate::model::connectors::edges::Space)).

use crate::read::geom::Pt;

/// Where a connector's own frame lies: its line in the frame its cells are measured in ([`Line`](crate::model::connectors::edges::Line) and [`Space`](crate::model::connectors::edges::Space)).
pub(in crate::model) struct Axes {
    pub(in crate::model) space: crate::model::connectors::edges::Space,
    pub(in crate::model) line: crate::model::connectors::edges::Line,
}

impl Axes {
    /// A place of the page (px) in the connector's frame (inches).
    pub(super) fn local(&self, p: Pt) -> (f64, f64) {
        self.line.to_frame(self.space.map(p))
    }
}
