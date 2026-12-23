//! A row of a section, in the shape's own frame.

use super::Binding;
use crate::draw::pen::edit::end_of;
use crate::draw::shapeops::CRow;
use kurbo::Point;

/// A row of a section, in the shape's own frame.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Vr {
    /// The row's `IX`.
    pub ix: u32,
    /// The row type `T` as the shape holds it.
    pub kind: String,
    /// Whether the row is one of the relative kinds (`RelMoveTo`, `RelLineTo`, `RelEllipticalArcTo`), which stay relative when written.
    pub rel: bool,
    /// The row, in absolute coordinates of the shape's own frame (`shape_ops::carry`).
    pub row: CRow,
    /// The cells of the row that hold a `GUARD` or a formula of another cell: (cell, what).
    pub held: Vec<(&'static str, Binding)>,
    /// The cells of the row that hold a formula of its own, neither a number nor a share of `Width` or `Height`: a fit of the frame leaves them.
    pub own: Vec<&'static str>,
    /// The cells (`X`, `Y`) that hold the reference of a closing row to the same cell of the section's first row (`Geometry1.X1`): the vertex goes where the first one goes,
    /// by itself, so an edit keeps the reference and is not refused for it.
    pub tied: Vec<&'static str>,
}

impl Vr {
    /// The first of `cells` this row holds a `GUARD` or a binding in, if any.
    pub(crate) fn held_in(&self, cells: &[&str]) -> Option<(&'static str, Binding)> {
        self.held.iter().find(|(name, _)| cells.contains(name)).copied()
    }

    /// Where the row ends, in the shape's frame.
    pub(crate) fn end(&self) -> Option<Point> {
        end_of(&self.row)
    }
}
