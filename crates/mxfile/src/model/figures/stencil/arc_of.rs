//! An ellipse about `centre` with half-axes `rx` and `ry`, turned by `phi`: the point at the angle `t`.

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

impl ArcOf {
    pub(super) fn at(&self, t: f64) -> P {
        let ((cos_p, sin_p), (cos_t, sin_t)) = ((self.phi.cos(), self.phi.sin()), (t.cos(), t.sin()));
        (self.centre.0 + self.rx * cos_p * cos_t - self.ry * sin_p * sin_t, self.centre.1 + self.rx * sin_p * cos_t + self.ry * cos_p * sin_t)
    }
}
