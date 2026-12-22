//! A frame of a symbol on its line: an origin, the unit way along the line, the unit way across it (to the left), and half the line's length between its points.

use super::P;

/// A frame of a symbol on its line: an origin, the unit way along the line, the unit way across it (to the left), and half the line's length between its points.
#[derive(Clone, Copy, Debug)]
pub(in crate::stencil) struct F {
    pub o: P,
    pub u: (f64, f64),
    pub n: (f64, f64),
    pub half: f64,
}

impl F {
    /// The place `s` along the line and `t` across it from the origin.
    pub(in crate::stencil) fn at(&self, s: f64, t: f64) -> P {
        (self.o.0 + self.u.0 * s + self.n.0 * t, self.o.1 + self.u.1 * s + self.n.1 * t)
    }

    /// Places along and across the line.
    pub(in crate::stencil) fn all(&self, list: &[(f64, f64)]) -> Vec<P> {
        list.iter().map(|(s, t)| self.at(*s, *t)).collect()
    }
}
