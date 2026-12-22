//! How a line is drawn in the EMF+ half.

use kurbo::BezPath;

use crate::plus::{Pen, Unit};

/// How a line is drawn in the EMF+ half.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum PlusLine {
    /// No EMF+ records: the file is not Dual, or the line draws nothing.
    Off,
    /// The paths of the line in twips and its pen (its width in twips, written in the item's unit): the line's own path (`own`), solid or
    /// with the pen's dashes, or its dashes as figures, cut between dashes into paths of at most 7,277 points, each drawn by its own
    /// `DrawPath`.
    Line { paths: Vec<BezPath>, pen: Pen, width: f64, own: bool },
    /// Drawn by GDI only, in a GetDC section.
    GdiOnly,
}

impl PlusLine {
    /// The unit of the line's item: EMUs with a dashed pen, else inches.
    pub(super) fn unit(&self) -> Unit {
        match self {
            PlusLine::Line { pen, .. } if pen.dashes.is_some() => Unit::Emu,
            _ => Unit::Inch,
        }
    }
}
