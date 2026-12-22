//! An ellipse on the page, as a centre and two conjugate half-diameters: what an arc goes on as beyond its end.

use std::f64::consts::{PI, TAU};

use kurbo::{Affine, Point, Vec2};

/// How many places of the ellipse are tried for the one nearest to a point, before the best is refined.
const TRIED: u32 = 64;

/// How many times the bracket round the best place tried is narrowed by a third: to a billionth of a turn.
const NARROWED: u32 = 50;

/// The points `centre + u cos t + v sin t`, `t` over a full turn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::snap) struct Round {
    pub centre: Point,
    pub u: Vec2,
    pub v: Vec2,
}

impl Round {
    /// The circle of `radius` about `centre`.
    pub(crate) fn circle(centre: Point, radius: f64) -> Round {
        Round { centre, u: Vec2::new(radius, 0.0), v: Vec2::new(0.0, radius) }
    }

    /// The ellipse carried by `map`, whose half-diameters go with its straight part; `None` when it is no ellipse any more (a half-diameter of nothing, or the two along one
    /// line) or a number of it is not finite.
    pub(super) fn carried(&self, map: Affine) -> Option<Round> {
        let [a, b, c, d, ..] = map.as_coeffs();
        let turn = |w: Vec2| Vec2::new(a * w.x + c * w.y, b * w.x + d * w.y);
        let carried = Round { centre: map * self.centre, u: turn(self.u), v: turn(self.v) };
        let (u, v) = (carried.u.hypot(), carried.v.hypot());
        let wide = carried.u.cross(carried.v).abs() > 1.0e-9 * u * v;
        (carried.centre.is_finite() && u.is_finite() && v.is_finite() && wide).then_some(carried)
    }

    /// The point at `t`.
    pub(crate) fn at(&self, t: f64) -> Point {
        self.centre + self.u * t.cos() + self.v * t.sin()
    }

    /// Which way the point moves at `t`, and how fast.
    pub(super) fn heading(&self, t: f64) -> Vec2 {
        self.v * t.cos() - self.u * t.sin()
    }

    /// Where the ellipse comes nearest to `p`.
    pub(crate) fn nearest(&self, p: Point) -> f64 {
        let far = |t: f64| (self.at(t) - p).hypot2();
        let step = TAU / f64::from(TRIED);
        let best = (0..TRIED).map(|i| f64::from(i) * step).min_by(|a, b| far(*a).total_cmp(&far(*b))).unwrap_or(0.0);
        let (mut lo, mut hi) = (best - step, best + step);
        for _ in 0..NARROWED {
            let third = (hi - lo) / 3.0;
            if far(lo + third) <= far(hi - third) { hi -= third } else { lo += third }
        }
        (0.5 * (lo + hi)).rem_euclid(TAU)
    }

    /// Where the line of the points `x` with `normal · x = offset` crosses the ellipse: twice, once (where it touches) or not at all.
    pub(crate) fn crossed_by(&self, normal: Vec2, offset: f64) -> Vec<f64> {
        let (a, b) = (normal.dot(self.u), normal.dot(self.v));
        let reach = a.hypot(b);
        let share = (offset - normal.dot(self.centre.to_vec2())) / reach;
        if !share.is_finite() || share.abs() > 1.0 {
            return Vec::new();
        }
        let (middle, half) = (b.atan2(a), share.acos());
        if half == 0.0 || half == PI { vec![middle + half] } else { vec![middle - half, middle + half] }
    }
}
