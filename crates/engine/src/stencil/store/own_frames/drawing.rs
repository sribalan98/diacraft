//! What a master's rule writes on it.

use crate::stencil::family_general::figure::Path;

use super::Point;
use super::block::Block;

/// What a master's rule writes on it.
pub(super) struct Drawing {
    /// The vector of its ends, in millimetres.
    pub(super) ends: (f64, f64),
    /// `PinX`, `PinY`, `Width`, `Height`, `LocPinX`, `LocPinY` and `Angle`, as formulas.
    pub(super) frame: [String; 7],
    pub(super) paths: Vec<Path>,
    pub(super) block: Option<Block>,
    /// The places of handles, by row name.
    pub(super) handles: Vec<(&'static str, Point)>,
    /// The places of the connection points, in their order.
    pub(super) points: Vec<Point>,
}

impl Drawing {
    pub(super) fn new(ends: (f64, f64), frame: [String; 7]) -> Drawing {
        Drawing { ends, frame, paths: Vec::new(), block: None, handles: Vec::new(), points: Vec::new() }
    }
}
