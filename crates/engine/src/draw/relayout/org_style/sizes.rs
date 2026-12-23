//! What the lengths of a card are worked out against: its width and height in drawing units, its unit, its capsule's radius and the drawing units to a paper inch.

use crate::stencil::orgchart::families::At;
use crate::stencil::orgchart::families::Family;
use crate::stencil::orgchart::families::NOMINAL;
use crate::stencil::orgchart::families::TALL;

/// What the lengths of a card are worked out against: its width and height in drawing units, its unit, its capsule's radius and the drawing units to a paper inch.
#[derive(Clone, Copy, Debug)]
pub(super) struct Sizes {
    pub(super) w: f64,
    pub(super) h: f64,
    pub(super) u: f64,
    pub(super) r: f64,
    pub(super) k: f64,
}

impl Sizes {
    pub(super) fn of(family: &Family, w: f64, h: f64, k: f64) -> Sizes {
        let nominal = if family.tall { TALL } else { NOMINAL };
        Sizes { w, h, u: (w / nominal.0).min(h / nominal.1), r: w.min(h) * 0.5, k }
    }

    pub(super) fn at(self, at: At) -> f64 {
        at.width * self.w + at.height * self.h + at.units * self.u + at.round * self.r
    }
}
