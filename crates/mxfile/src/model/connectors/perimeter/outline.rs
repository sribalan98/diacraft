//! An outline in the shape's own box: px from its top-left corner, y down.

use crate::read::geom::Pt;

/// An outline in the shape's own box: px from its top-left corner, y down.
#[derive(Clone, Debug, PartialEq)]
pub(in crate::model) enum Outline {
    /// The whole box.
    Rect,
    /// An ellipse about the box's centre with these half-axes.
    Ellipse { rx: f64, ry: f64 },
    /// A closed polygon: its corners, the last joined to the first.
    Poly(Vec<Pt>),
}

impl Outline {
    /// How many pieces the outline has: the steps a crossing walks, charged by the caller.
    pub(in crate::model) fn size(&self) -> usize {
        match self {
            Outline::Rect | Outline::Ellipse { .. } => 4,
            Outline::Poly(points) => points.len(),
        }
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/mxfile/src/model/connectors/perimeter/outline/tests.rs"]
mod tests;
