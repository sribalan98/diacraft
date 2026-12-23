//! The connector whose ends are placed.

use super::Which;
use crate::read::cells::{Cell, Link};
use crate::read::geom::Pt;
use crate::style::Style;

/// The connector whose ends are placed.
pub(in crate::model) struct Conn<'a> {
    pub(in crate::model) cell: &'a Cell,
    /// Its style, resolved as a connector's.
    pub(in crate::model) style: &'a Style,
    /// Where the origin of its geometry is on the page.
    pub(in crate::model) frame: Pt,
    /// Its waypoints, on the page.
    pub(in crate::model) mids: &'a [Pt],
    /// Its route is a loop.
    pub(in crate::model) looped: bool,
}

impl Conn<'_> {
    /// Both its ends name one cell.
    pub(super) fn same_shape(&self) -> bool {
        matches!((self.cell.source, self.cell.target), (Link::Cell(a), Link::Cell(b)) if a == b)
    }

    /// The next point of the route for the end `w`: the first waypoint for the source and the last for the target.
    pub(super) fn way_ref(&self, w: Which) -> Option<Pt> {
        match w {
            Which::Source => self.mids.first().copied(),
            Which::Target => self.mids.last().copied(),
        }
    }
}
