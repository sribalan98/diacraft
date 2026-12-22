//! A piece of a run after the pen: its control points, then its end.

use crate::generators::icons::svg::pt::Pt;

/// A piece of a run after the pen: its control points, then its end.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Seg {
    Line(Pt),
    Quad(Pt, Pt),
    Cubic(Pt, Pt, Pt),
}

impl Seg {
    pub(super) fn points(self) -> [Option<Pt>; 3] {
        match self {
            Seg::Line(p) => [Some(p), None, None],
            Seg::Quad(a, p) => [Some(a), Some(p), None],
            Seg::Cubic(a, b, p) => [Some(a), Some(b), Some(p)],
        }
    }
}
