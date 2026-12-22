//! The pen DiaCraft's own drawings are made with: points on the 24 by 24 grid, x right and **y down**, as a person draws; each run
//! is turned into shares of the square, y up, as it is drawn. A run is open until [`Pen::close`] takes the pen back to its start.

use crate::iconset::IconSeg;
use crate::stencil::maths::SameMaths;

use super::{KAPPA, MAX_RUNS, MAX_SEGS, Run, share};

/// The pen DiaCraft's own drawings are made with: points on the 24 by 24 grid, x right and **y down**, as a person draws; each run
/// is turned into shares of the square, y up, as it is drawn. A run is open until [`Pen::close`] takes the pen back to its start.
#[derive(Default)]
pub(in crate::stencil) struct Pen {
    pub(super) runs: Vec<Run>,
    at: (f64, f64),
    start: (f64, f64),
    open: bool,
    segs: usize,
}

impl Pen {
    /// Lifts the pen and puts it down at (x, y).
    pub(in crate::stencil) fn m(&mut self, x: f64, y: f64) -> &mut Pen {
        self.open = false;
        self.at = (x, y);
        self.start = (x, y);
        self
    }

    fn seg(&mut self, seg: IconSeg, end: (f64, f64)) -> &mut Pen {
        if self.segs >= MAX_SEGS {
            return self;
        }
        if !self.open {
            if self.runs.len() >= MAX_RUNS {
                return self;
            }
            self.runs.push(Run { start: share(self.at), segs: Vec::new() });
            self.open = true;
        }
        if let Some(run) = self.runs.last_mut() {
            run.segs.push(seg);
            self.segs += 1;
        }
        self.at = end;
        self
    }

    /// A line to (x, y).
    pub(in crate::stencil) fn l(&mut self, x: f64, y: f64) -> &mut Pen {
        let (sx, sy) = share((x, y));
        self.seg(IconSeg::Line(sx, sy), (x, y))
    }

    /// Lines through each point in turn.
    pub(in crate::stencil) fn lines(&mut self, points: &[(f64, f64)]) -> &mut Pen {
        for &(x, y) in points {
            self.l(x, y);
        }
        self
    }

    /// A cubic curve with the controls (a, b) and (c, d) to (x, y).
    pub(in crate::stencil) fn c(&mut self, a: f64, b: f64, c: f64, d: f64, x: f64, y: f64) -> &mut Pen {
        let ((sa, sb), (sc, sd), (sx, sy)) = (share((a, b)), share((c, d)), share((x, y)));
        self.seg(IconSeg::Cubic(sa, sb, sc, sd, sx, sy), (x, y))
    }

    /// A quadratic curve with the control (a, b) to (x, y).
    pub(in crate::stencil) fn q(&mut self, a: f64, b: f64, x: f64, y: f64) -> &mut Pen {
        let ((sa, sb), (sx, sy)) = (share((a, b)), share((x, y)));
        self.seg(IconSeg::Quad(sa, sb, sx, sy), (x, y))
    }

    /// Back to where the run started, with a line when the pen is not there, and the run closed.
    pub(in crate::stencil) fn close(&mut self) -> &mut Pen {
        if self.open && (self.at.0 - self.start.0).abs() + (self.at.1 - self.start.1).abs() > 1e-9 {
            self.l(self.start.0, self.start.1);
        }
        self.open = false;
        self
    }

    /// A line from (x1, y1) to (x2, y2), a run of its own.
    pub(in crate::stencil) fn line(&mut self, x1: f64, y1: f64, x2: f64, y2: f64) -> &mut Pen {
        self.m(x1, y1).l(x2, y2)
    }

    /// An open polyline, a run of its own.
    pub(in crate::stencil) fn poly(&mut self, points: &[(f64, f64)]) -> &mut Pen {
        if let Some((&(x, y), rest)) = points.split_first() {
            self.m(x, y).lines(rest);
        }
        self
    }

    /// A closed polygon, a run of its own.
    pub(in crate::stencil) fn polygon(&mut self, points: &[(f64, f64)]) -> &mut Pen {
        self.poly(points).close()
    }

    /// An arc of the ellipse about (cx, cy) with the radii rx and ry, from the angle `from` to `to` in degrees (0 to the right, 90 **down**, as on the
    /// grid), as cubic curves of at most a quarter turn each, from where the pen is: the pen goes to the arc's start with a line when it is elsewhere,
    /// or starts there when it is lifted.
    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "pieces is clamped to 1 to 16 before the cast")]
    pub(in crate::stencil) fn arc(&mut self, cx: f64, cy: f64, rx: f64, ry: f64, from: f64, to: f64) -> &mut Pen {
        let point = |deg: f64| {
            let r = deg.to_radians();
            (cx + rx * r.same_cos(), cy + ry * r.same_sin())
        };
        let begin = point(from);
        if self.open {
            if (self.at.0 - begin.0).abs() + (self.at.1 - begin.1).abs() > 1e-9 {
                self.l(begin.0, begin.1);
            }
        } else {
            self.m(begin.0, begin.1);
        }
        let sweep = to - from;
        // At most a quarter turn a piece, and at most 16 pieces.
        let pieces = (sweep.abs() / 90.0).ceil().clamp(1.0, 16.0);
        let step = sweep / pieces;
        let k = (4.0 / 3.0) * (step.to_radians() / 4.0).same_tan();
        let mut angle = from;
        for _ in 0..(pieces as usize) {
            let (a0, a1) = (angle.to_radians(), (angle + step).to_radians());
            let (p0, p1) = ((cx + rx * a0.same_cos(), cy + ry * a0.same_sin()), (cx + rx * a1.same_cos(), cy + ry * a1.same_sin()));
            let c1 = (p0.0 - k * rx * a0.same_sin(), p0.1 + k * ry * a0.same_cos());
            let c2 = (p1.0 + k * rx * a1.same_sin(), p1.1 - k * ry * a1.same_cos());
            self.c(c1.0, c1.1, c2.0, c2.1, p1.0, p1.1);
            angle += step;
        }
        self
    }

    /// A whole ellipse about (cx, cy), a closed run of its own.
    pub(in crate::stencil) fn ellipse(&mut self, cx: f64, cy: f64, rx: f64, ry: f64) -> &mut Pen {
        let (kx, ky) = (rx * KAPPA, ry * KAPPA);
        self.m(cx + rx, cy)
            .c(cx + rx, cy + ky, cx + kx, cy + ry, cx, cy + ry)
            .c(cx - kx, cy + ry, cx - rx, cy + ky, cx - rx, cy)
            .c(cx - rx, cy - ky, cx - kx, cy - ry, cx, cy - ry)
            .c(cx + kx, cy - ry, cx + rx, cy - ky, cx + rx, cy)
            .close()
    }

    /// A whole circle, a closed run of its own.
    pub(in crate::stencil) fn circle(&mut self, cx: f64, cy: f64, r: f64) -> &mut Pen {
        self.ellipse(cx, cy, r, r)
    }

    /// A dot: a circle of a tenth of a unit, which the round stroke draws as a dot as wide as the stroke.
    pub(in crate::stencil) fn dot(&mut self, x: f64, y: f64) -> &mut Pen {
        self.circle(x, y, 0.1)
    }

    /// A box with corners rounded by `r`, a closed run of its own (from its left top corner to its right bottom one).
    pub(in crate::stencil) fn rounded(&mut self, x0: f64, y0: f64, x1: f64, y1: f64, r: f64) -> &mut Pen {
        let r = r.min((x1 - x0) / 2.0).min((y1 - y0) / 2.0).max(0.0);
        let k = r * (1.0 - KAPPA);
        self.m(x0 + r, y0)
            .l(x1 - r, y0)
            .c(x1 - k, y0, x1, y0 + k, x1, y0 + r)
            .l(x1, y1 - r)
            .c(x1, y1 - k, x1 - k, y1, x1 - r, y1)
            .l(x0 + r, y1)
            .c(x0 + k, y1, x0, y1 - k, x0, y1 - r)
            .l(x0, y0 + r)
            .c(x0, y0 + k, x0 + k, y0, x0 + r, y0)
            .close()
    }
}
