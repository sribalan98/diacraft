//! A segment measured and found long enough to sketch.

use kurbo::{CubicBez, ParamCurve, ParamCurveArclen, ParamCurveDeriv, Point, Vec2};

/// A segment measured and found long enough to sketch.
pub(super) enum Measured {
    Line { from: Point, to: Point, length: f64 },
    Curve { curve: CubicBez, length: f64, accuracy: f64 },
}

impl Measured {
    /// The point at `along` the segment's length and the way the segment runs there, a unit long.
    pub(super) fn at(&self, along: f64) -> (Point, Vec2) {
        match *self {
            Measured::Line { from, to, length } => (from.lerp(to, along / length), (to - from) / length),
            Measured::Curve { curve, accuracy, .. } => {
                let t = curve.inv_arclen(along, accuracy);
                (curve.eval(t), direction_at(&curve, t))
            }
        }
    }

    /// The way the segment leaves its start and comes into its end, each a unit long.
    pub(super) fn end_tangents(&self) -> (Vec2, Vec2) {
        match *self {
            Measured::Line { from, to, length } => ((to - from) / length, (to - from) / length),
            Measured::Curve { curve: c, .. } => (
                // A control point that sits on its end says nothing: the next one does.
                first_direction(&[c.p1 - c.p0, c.p2 - c.p0, c.p3 - c.p0]),
                first_direction(&[c.p3 - c.p2, c.p3 - c.p1, c.p3 - c.p0]),
            ),
        }
    }
}

/// The way a curve runs at `t`, a unit long. At a cusp, where it stands still, the way it turns, and failing that its chord.
fn direction_at(curve: &CubicBez, t: f64) -> Vec2 {
    let speed = curve.deriv();
    first_direction(&[speed.eval(t).to_vec2(), speed.deriv().eval(t).to_vec2(), curve.p3 - curve.p0])
}

/// The first of `ways` that points anywhere, a unit long; nought when none does, which leaves a point where it is.
fn first_direction(ways: &[Vec2]) -> Vec2 {
    let longest = ways.iter().map(|w| w.hypot()).fold(0.0, f64::max);
    ways.iter()
        .map(|w| (*w, w.hypot()))
        .find(|&(_, length)| length.is_finite() && length > longest * 1.0e-12)
        .map_or(Vec2::ZERO, |(w, length)| w / length)
}
