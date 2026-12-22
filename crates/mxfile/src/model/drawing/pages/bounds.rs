//! The extent of a drawing: the corners of the smallest box that holds every part of it, in px.

use crate::read::geom::{Pt, Rect};

/// The extent of a drawing: the corners of the smallest box that holds every part of it, in px.
#[derive(Debug, Clone, Copy)]
pub(in crate::model) struct Bounds {
    pub(super) any: bool,
    pub(super) min: Pt,
    pub(super) max: Pt,
}

impl Bounds {
    pub(in crate::model) fn new() -> Bounds {
        Bounds { any: false, min: Pt::default(), max: Pt::default() }
    }

    /// Takes in a point.
    pub(in crate::model) fn point(&mut self, p: Pt) {
        if !p.x.is_finite() || !p.y.is_finite() {
            return;
        }
        if self.any {
            self.min = Pt { x: self.min.x.min(p.x), y: self.min.y.min(p.y) };
            self.max = Pt { x: self.max.x.max(p.x), y: self.max.y.max(p.y) };
        } else {
            self.any = true;
            self.min = p;
            self.max = p;
        }
    }

    /// Takes in a box turned by `degrees` (draw.io's `rotation`, clockwise) about its centre: the box that holds the turned one. A half turn and a whole one leave the box as it is, and a
    /// quarter swaps its sides, exactly (a sine of 10^-16 would put a tile's edge inside a box that ends on it).
    pub(in crate::model) fn turned(&mut self, r: Rect, degrees: f64) {
        let (w, h) = match degrees.is_finite().then(|| degrees.rem_euclid(180.0)) {
            None | Some(0.0) => (r.width, r.height),
            Some(90.0) => (r.height, r.width),
            Some(d) => {
                let (sin, cos) = d.to_radians().sin_cos();
                (r.width * cos.abs() + r.height * sin.abs(), r.width * sin.abs() + r.height * cos.abs())
            }
        };
        let c = r.centre();
        self.point(Pt { x: c.x - w * 0.5, y: c.y - h * 0.5 });
        self.point(Pt { x: c.x + w * 0.5, y: c.y + h * 0.5 });
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/mxfile/src/model/drawing/pages/bounds/tests.rs"]
mod tests;
