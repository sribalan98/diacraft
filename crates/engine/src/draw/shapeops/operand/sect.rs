//! One shown `Geometry` section of an operand, in the container's coordinates.

use diacraft_geom::GeomRow;
use diacraft_geom::SectionFlags;
use kurbo::BezPath;

/// One shown `Geometry` section of an operand, in the container's coordinates.
#[derive(Debug)]
pub(in crate::draw::shapeops) struct Sect {
    pub ix: Option<u32>,
    pub flags: SectionFlags,
    pub no_snap: bool,
    pub no_quick_drag: bool,
    /// The rows as numbers, in the shape's own frame: kept for Combine, which carries them, and empty for the others.
    pub rows: Vec<GeomRow>,
    /// How many rows the section holds, kept or not: what Fit Curve compares a fit's rows with.
    pub row_count: usize,
    /// The path as drawn, with a gap at each move.
    pub stroke: BezPath,
    /// The ring that is filled: every move a straight edge, closed once.
    pub fill: BezPath,
    /// Whether the ring may cover an area (`ops::may_cover_area`): a line there and back, a point and a run along one line cover none.
    pub covers: bool,
    /// Whether some run of the path does not come back to where it started.
    pub open: bool,
}

impl Sect {
    /// Whether the section has a fill area: it takes the fill (`NoFill` 0) and its ring may cover an area. An open path along one line with `NoFill` 0 takes the fill and has
    /// none, so it is an open section, which Subtract keeps.
    pub(in crate::draw::shapeops) fn takes_fill(&self) -> bool {
        !self.flags.no_fill && self.covers
    }
}
