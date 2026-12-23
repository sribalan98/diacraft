//! An ellipse about `centre` with half-axes `rx` and `ry`, turned by `phi`: the point at the angle `t`; and SVG's form of an arc as such an ellipse.

use std::f64::consts::TAU;

use super::P;

/// An ellipse about `centre` with half-axes `rx` and `ry`, turned by `phi`: the point at the angle `t`.
#[derive(Debug, Clone, Copy)]
pub(super) struct ArcOf {
    pub(super) centre: P,
    pub(super) rx: f64,
    pub(super) ry: f64,
    pub(super) phi: f64,
    pub(super) start: f64,
    pub(super) sweep: f64,
}

/// What an `arc` command is.
pub(super) enum ArcForm {
    /// The ends are the same place: nothing is drawn (SVG).
    Nothing,
    /// A radius of 0, or numbers that make none: a line (SVG).
    Line,
    Ellipse(ArcOf),
}

impl ArcOf {
    pub(super) fn at(&self, t: f64) -> P {
        let ((cos_p, sin_p), (cos_t, sin_t)) = ((self.phi.cos(), self.phi.sin()), (t.cos(), t.sin()));
        (self.centre.0 + self.rx * cos_p * cos_t - self.ry * sin_p * sin_t, self.centre.1 + self.rx * sin_p * cos_t + self.ry * cos_p * sin_t)
    }
}

/// SVG's endpoint form of an arc as a centre and angles (SVG 2, the implementation notes of arcs), the radii scaled up when too small to reach. No division is by zero: the radii are
/// above 0 and the ends differ before any is made.
pub(super) fn arc_form(from: P, rx: f64, ry: f64, rotation: f64, large: bool, sweep: bool, to: P) -> ArcForm {
    if from == to {
        return ArcForm::Nothing;
    }
    let (mut rx, mut ry) = (rx.abs(), ry.abs());
    // A radius that is 0 or no number.
    if rx.is_nan() || ry.is_nan() || rx <= 0.0 || ry <= 0.0 {
        return ArcForm::Line;
    }
    let phi = rotation.to_radians();
    let (cos, sin) = (phi.cos(), phi.sin());
    let (dx, dy) = ((from.0 - to.0) / 2.0, (from.1 - to.1) / 2.0);
    let (x1, y1) = (cos * dx + sin * dy, -sin * dx + cos * dy);
    let reach = (x1 / rx).powi(2) + (y1 / ry).powi(2);
    if reach > 1.0 {
        let grow = reach.sqrt();
        rx *= grow;
        ry *= grow;
    }
    let below = (rx * y1).powi(2) + (ry * x1).powi(2);
    if below.is_nan() || below <= 0.0 {
        return ArcForm::Line;
    }
    let above = (rx * ry).powi(2) - below;
    let mut factor = (above / below).max(0.0).sqrt();
    if large == sweep {
        factor = -factor;
    }
    let (cx1, cy1) = (factor * rx * y1 / ry, -factor * ry * x1 / rx);
    let centre = (cos * cx1 - sin * cy1 + (from.0 + to.0) / 2.0, sin * cx1 + cos * cy1 + (from.1 + to.1) / 2.0);
    let angle = |x: f64, y: f64| y.atan2(x);
    let start = angle((x1 - cx1) / rx, (y1 - cy1) / ry);
    let end = angle((-x1 - cx1) / rx, (-y1 - cy1) / ry);
    let mut turn = end - start;
    if sweep && turn < 0.0 {
        turn += TAU;
    } else if !sweep && turn > 0.0 {
        turn -= TAU;
    }
    let arc = ArcOf { centre, rx, ry, phi, start, sweep: turn };
    let finite = [centre.0, centre.1, rx, ry, start, turn].iter().all(|v| v.is_finite());
    if finite { ArcForm::Ellipse(arc) } else { ArcForm::Line }
}
