//! A box `(x0, y0)` to `(x1, y1)` in shares, in which a glyph is drawn in its own unit square.

use crate::stencil::family_general::figure::Path;
use crate::stencil::maths::SameMaths;

use super::{line, oval};

/// A box `(x0, y0)` to `(x1, y1)` in shares, in which a glyph is drawn in its own unit square.
#[derive(Clone, Copy, Debug)]
pub(in crate::stencil) struct Bx(pub f64, pub f64, pub f64, pub f64);

impl Bx {
    pub(in crate::stencil) const ALL: Bx = Bx(0.0, 0.0, 1.0, 1.0);

    fn p(self, u: f64, v: f64) -> (f64, f64) {
        (self.0 + (self.2 - self.0) * u, self.1 + (self.3 - self.1) * v)
    }

    /// A closed polygon through unit places of the box.
    pub(in crate::stencil) fn poly(self, points: &[(f64, f64)]) -> Path {
        Path::shares(&points.iter().map(|(u, v)| self.p(*u, *v)).collect::<Vec<_>>())
    }

    /// An open line through unit places of the box.
    pub(in crate::stencil) fn line(self, points: &[(f64, f64)]) -> Path {
        line(&points.iter().map(|(u, v)| self.p(*u, *v)).collect::<Vec<_>>())
    }

    /// A rectangle of unit places of the box.
    pub(in crate::stencil) fn rect(self, u0: f64, v0: f64, u1: f64, v1: f64) -> Path {
        self.poly(&[(u0, v0), (u1, v0), (u1, v1), (u0, v1)])
    }

    /// An ellipse about a unit place with unit half axes.
    pub(in crate::stencil) fn oval(self, u: f64, v: f64, ru: f64, rv: f64) -> Path {
        let (x, y) = self.p(u, v);
        oval(x, y, ru * (self.2 - self.0), rv * (self.3 - self.1))
    }

    /// An open arc of the ellipse about `(u, v)` with half axes `(ru, rv)` from the angle `a0` to `a1` (radians), as a line of short pieces.
    pub(in crate::stencil) fn arc(self, (u, v): (f64, f64), (ru, rv): (f64, f64), a0: f64, a1: f64) -> Path {
        let n = 12;
        let points: Vec<(f64, f64)> = (0..=n)
            .map(|k| {
                let a = a0 + (a1 - a0) * f64::from(k) / f64::from(n);
                (u + ru * a.same_cos(), v + rv * a.same_sin())
            })
            .collect();
        self.line(&points)
    }
}
