//! A point of a `points` list: shares of the box from its top-left corner (draw.io's y is down) and an offset in px.

use crate::read::geom::clamp_px;

/// A point of a `points` list: shares of the box from its top-left corner (draw.io's y is down) and an offset in px.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::model) struct Cp {
    pub(in crate::model) x: f64,
    pub(in crate::model) y: f64,
    pub(in crate::model) dx: f64,
    pub(in crate::model) dy: f64,
}

impl Cp {
    /// The same point on a shape drawn mirrored from left to right (`flip.0`) or from top to bottom (`flip.1`): the share taken from 1, and its offset the other way round.
    pub(in crate::model) fn mirrored(self, flip: (bool, bool)) -> Cp {
        let across = if flip.0 { Cp { x: 1.0 - self.x, dx: -self.dx, ..self } } else { self };
        if flip.1 { Cp { y: 1.0 - across.y, dy: -across.dy, ..across } } else { across }
    }

    /// The fractions used by both the row and its grid entry. Keep the supplied fraction and pixel offset whenever the resulting coordinate fits R33.
    pub(super) fn shares(self, w: f64, h: f64) -> (f64, f64) {
        let fit = |share: f64, size: f64, offset: f64| {
            let px = share * size + offset;
            let bounded = clamp_px(px);
            if px == bounded || size == 0.0 { share } else { (bounded - offset) / size }
        };
        (fit(self.x, w, self.dx), fit(self.y, h, self.dy))
    }
}
