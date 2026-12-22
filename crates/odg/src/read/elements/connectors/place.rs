//! The box a shape's `draw:glue-point` lengths are measured in, and how the model's frame stands to the page.

use crate::read::Boxed;
use crate::read::elements::connectors::Extent;
use crate::read::elements::connectors::Linear;

/// The box a shape's `draw:glue-point` lengths are measured in, and how the model's frame stands to the page.
///
/// **LibreOffice 26.8.2.2 places such a point in the page's axes, from the box the shape takes up on the page, and turns and mirrors it with nothing**: a point
/// written as lengths with no `draw:align` (LibreOffice's own form, shares of the box from its centre) and one with `draw:align` (a length from the box's corner or side)
/// are where they would be on the shape's box, whatever the turn of `draw:transform`, its own flip and the mirrors of a custom shape's geometry (measured on custom
/// shapes in every mirror state at 0, 30 and 135 degrees and beside `scale (1 -1)` and `scale (-1 1)`, and on rectangles and ellipses turned and flipped by their
/// transform: every end within 0.005 inch of where LibreOffice put it). The model's rows are in the shape's own frame, which turns and flips with it, so the row is the
/// point taken back through the shape's turn and flips. With no turn and no flip that is the frame's own reading, the one gives.
///
/// **A point's way out** (`draw:escape-direction` `left`, `right`, `up`, `down`) is the page's own direction too (right-angled connectors to such points of
/// custom shapes, rectangles and polygons turned 0, 30, 90 and 135 degrees, mirrored and flipped by their transform all leave the point that way on the page), so
/// `DirX` and `DirY` are that direction taken back through the turn and the flips.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Place {
    /// The model's `Angle` (radians, counterclockwise) and its flips (`FlipX`, `FlipY`).
    pub angle: f64,
    pub flip: (bool, bool),
    pub boxed: Boxed,
}

impl Place {
    /// Whether the reading of R17 in the frame is LibreOffice's: the shape's frame stands square on the page and unflipped and the box is the frame's, or the box is not
    /// measured. A line that is level and runs from left to right has its own frame for a box.
    pub(crate) fn is_own(&self) -> bool {
        let square = self.angle == 0.0 && !self.flip.0 && !self.flip.1;
        match self.boxed {
            Boxed::Own => true,
            Boxed::Outline(e) => square && e.is_frame(),
            Boxed::Frame | Boxed::Ellipse | Boxed::Line => square,
        }
    }

    /// The turn's sine and cosine, with what is past twelve places left out: a quarter turn read from radians is a quarter turn.
    pub(super) fn sin_cos(&self) -> (f64, f64) {
        let snap = |v: f64| if v.abs() < 1.0e-12 { 0.0 } else { v };
        (snap(self.angle.sin()), snap(self.angle.cos()))
    }

    /// The box on the page about the pin, for a shape of `w` by `h` (inches).
    pub(super) fn extent(&self, (w, h): (f64, f64)) -> Extent {
        let (s, c) = self.sin_cos();
        match self.boxed {
            Boxed::Outline(e) => e,
            // A line's two ends: `|c| W` by `|s| W`.
            Boxed::Line => {
                let x = Linear { w: c.abs() / 2.0, ..Linear::ZERO };
                let y = Linear { w: s.abs() / 2.0, ..Linear::ZERO };
                Extent { left: x.times(-1.0), right: x, bottom: y.times(-1.0), top: y }
            }
            // A whole ellipse's own extent at this size: `hypot(W cos, H sin)` by `hypot(W sin, H cos)`, a share of the width and of the height.
            Boxed::Ellipse if w > 0.0 && h > 0.0 => {
                let (ew, eh) = ((w * c).hypot(h * s), (w * s).hypot(h * c));
                let x = Linear { w: ew / w / 2.0, ..Linear::ZERO };
                let y = Linear { h: eh / h / 2.0, ..Linear::ZERO };
                Extent { left: x.times(-1.0), right: x, bottom: y.times(-1.0), top: y }
            }
            // The turned frame's box: `|c| W + |s| H` by `|s| W + |c| H`.
            _ => {
                let x = Linear { w: c.abs() / 2.0, h: s.abs() / 2.0, c: 0.0 };
                let y = Linear { w: s.abs() / 2.0, h: c.abs() / 2.0, c: 0.0 };
                Extent { left: x.times(-1.0), right: x, bottom: y.times(-1.0), top: y }
            }
        }
    }

    /// A point of the page about the pin (`x`, `y`, page axes, y up) in the shape's own frame, from its bottom left: back through the turn, then the flips, plus half the
    /// size.
    pub(super) fn local(&self, x: Linear, y: Linear) -> (Linear, Linear) {
        let (s, c) = self.sin_cos();
        let (fx, fy) = (if self.flip.0 { -1.0 } else { 1.0 }, if self.flip.1 { -1.0 } else { 1.0 });
        let lx = x.times(c).plus(y.times(s)).times(fx);
        let ly = x.times(-s).plus(y.times(c)).times(fy);
        (Linear { w: 0.5, ..Linear::ZERO }.plus(lx), Linear { h: 0.5, ..Linear::ZERO }.plus(ly))
    }

    /// A direction of the page (y up) in the shape's own frame: back through the turn, then the flips. What is past twelve places is left out.
    pub(super) fn local_direction(&self, (dx, dy): (f64, f64)) -> (f64, f64) {
        let (s, c) = self.sin_cos();
        let (fx, fy) = (if self.flip.0 { -1.0 } else { 1.0 }, if self.flip.1 { -1.0 } else { 1.0 });
        let snap = |v: f64| {
            let r = (v * 1.0e12).round() / 1.0e12;
            if r.is_finite() && r != 0.0 { r } else { 0.0 }
        };
        (snap((dx * c + dy * s) * fx), snap((-dx * s + dy * c) * fy))
    }

    /// **The inverse of [`Place::local`] and of how [`placed`] reads LibreOffice's own form** (for the writer of a `draw:glue-point`): a point of the shape's own frame
    /// (`x` and `y` inches from its bottom left, y up) as the place LibreOffice reads it at, a share of the box on the page of the shape of `size` from the box's centre, `x` right and `y`
    /// **down** the page (10 cm of `svg:x` and `svg:y` is the whole box). Forward through the mirrors and then the turn (the reader undoes the turn and then the mirrors); the box is
    /// [`Place::extent`]'s. `None` for a box with no width or height (a line's box has none along an axis it runs square to, where the share is 0: its points are on it), or a
    /// place that is no number.
    pub(crate) fn page_share(&self, (x, y): (f64, f64), size: (f64, f64)) -> Option<(f64, f64)> {
        let (s, c) = self.sin_cos();
        let (fx, fy) = (if self.flip.0 { -1.0 } else { 1.0 }, if self.flip.1 { -1.0 } else { 1.0 });
        // About the frame's centre, mirrored: the reader's `local` ends with the mirrors, so the page's offset is found from the local one with them undone and the turn put on.
        let (ax, ay) = ((x - size.0 / 2.0) * fx, (y - size.1 / 2.0) * fy);
        let (px, py) = (ax * c - ay * s, ax * s + ay * c);
        let e = self.extent(size);
        let (bw, bh) = (e.right.plus(e.left.times(-1.0)).at(size), e.top.plus(e.bottom.times(-1.0)).at(size));
        let (mx, my) = (e.mid_x().at(size), e.mid_y().at(size));
        let line = self.boxed == Boxed::Line;
        let along = |offset: f64, length: f64| if length > 0.0 { Some(offset / length) } else { line.then_some(0.0) };
        let share = (along(px - mx, bw)?, along(-(py - my), bh)?);
        (share.0.is_finite() && share.1.is_finite()).then_some(share)
    }

    /// A direction of the shape's own frame (y up) as the page's: the inverse of [`Place::local_direction`], forward through the mirrors and then the turn. The turn's sine and cosine are
    /// the reader's, with what is past twelve places left out, so a quarter turn gives an axis exactly.
    pub(crate) fn page_direction(&self, (dx, dy): (f64, f64)) -> (f64, f64) {
        let (s, c) = self.sin_cos();
        let (fx, fy) = (if self.flip.0 { -1.0 } else { 1.0 }, if self.flip.1 { -1.0 } else { 1.0 });
        let (ax, ay) = (dx * fx, dy * fy);
        let snap = |v: f64| {
            let r = (v * 1.0e12).round() / 1.0e12;
            if r.is_finite() && r != 0.0 { r } else { 0.0 }
        };
        (snap(ax * c - ay * s), snap(ax * s + ay * c))
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/read/elements/connectors/place/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../../kani-tests/crates/odg/src/read/elements/connectors/place/kani_proofs.rs"]
mod kani_proofs;
