//! How the page paints the shape whose geometry is read (`diacraft_render`'s `Looks` and `Frame::enter`): what its `LinePattern`, `FillPattern` and `DisplayMode` say, the same cells read the same way.

use super::Ink;

/// How the page paints the shape whose geometry is read (`diacraft_render`'s `Looks` and `Frame::enter`): what its `LinePattern`, `FillPattern` and `DisplayMode` say, the same cells read the
/// same way.
#[derive(Clone, Copy)]
pub(super) struct Look {
    /// `LinePattern` is not 0: the shape has a line (a missing cell reads 0).
    pub(super) line: bool,
    /// `FillPattern` is 0: no path of the shape is filled, whatever its section says (`SectionFlags::paint`).
    pub(super) fill_none: bool,
    /// `DisplayMode` is not 0 (a missing cell reads 2): the shape's own geometry is drawn, behind its members at 1 and in front of them at 2.
    pub(super) shown: bool,
    /// The shape's fill shows on white paper ([`fill_shows`](crate::edit::scene::fill_shows)). Read for a tile alone: `false` in any other reading.
    pub(super) colour: bool,
}

impl Look {
    /// What the page puts on the paths of a section that may be filled (`fill`) and stroked (`stroke`).
    pub(super) fn ink(self, fill: bool, stroke: bool) -> Ink {
        Ink { line: self.shown && stroke && self.line, colour: self.shown && fill && self.colour }
    }
}
