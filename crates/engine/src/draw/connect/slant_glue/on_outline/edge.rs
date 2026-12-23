//! What an end of the leg goes onto.

use kurbo::{BezPath, ParamCurve, ParamCurveNearest, Point};

use super::{P, point};

/// How close, in drawing units, a place on a curve is found to the nearest one: far below what a drawing shows, and what a rounded sum can tell apart.
const NEAREST_ACCURACY: f64 = 1.0e-9;

/// What an end of the leg goes onto.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Edge<'a> {
    /// The box: the end stays on its side.
    Box,
    /// The paths the shape draws, on the page, in drawing units.
    Paths(&'a [BezPath]),
}

impl Edge<'_> {
    /// The point of the outline nearest `toward` (for an end glued to the whole of a shape that has no connection point): `None` for the box, which has no paths to
    /// look at, and for an outline that gives no place with numbers.
    pub(crate) fn nearest(self, toward: P) -> Option<P> {
        let Edge::Paths(paths) = self else { return None };
        if !(toward.0.is_finite() && toward.1.is_finite()) {
            return None;
        }
        let to = point(toward);
        let mut best: Option<(f64, Point)> = None;
        for piece in paths.iter().flat_map(BezPath::segments) {
            let near = piece.nearest(to, NEAREST_ACCURACY);
            if best.is_none_or(|(least, _)| near.distance_sq < least) {
                best = Some((near.distance_sq, piece.eval(near.t)));
            }
        }
        best.map(|(_, at)| (at.x, at.y)).filter(|at| at.0.is_finite() && at.1.is_finite())
    }
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/engine/src/draw/connect/slant_glue/on_outline/edge/tests.rs"]
mod tests;
