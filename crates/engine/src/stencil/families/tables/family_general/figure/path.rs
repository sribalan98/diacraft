//! A `Geometry` section.

use super::{E, h, w};

/// One row of a path.
#[derive(Clone, Debug)]
pub(in crate::stencil) enum Seg {
    Move(E, E),
    Line(E, E),
    /// An elliptical arc to `to` through `via`, whose axes are along the box's and have the ratio `ratio` (x over y).
    Arc {
        to: (E, E),
        via: (E, E),
        ratio: E,
    },
    /// The ellipse about `centre` with the half axes `rx` and `ry`; it is the whole path.
    Ellipse {
        centre: (E, E),
        rx: E,
        ry: E,
    },
}

/// A `Geometry` section.
#[derive(Clone, Debug)]
pub(in crate::stencil) struct Path {
    pub segs: Vec<Seg>,
    pub fill: bool,
    pub stroke: bool,
    /// A formula that hides the section (`NoShow`).
    pub hidden: Option<String>,
}

impl Path {
    /// A filled and stroked path from `at`.
    pub(in crate::stencil) fn from(x: E, y: E) -> Path {
        Path { segs: vec![Seg::Move(x, y)], fill: true, stroke: true, hidden: None }
    }

    pub(in crate::stencil) fn line(mut self, x: E, y: E) -> Path {
        self.segs.push(Seg::Line(x, y));
        self
    }

    pub(in crate::stencil) fn arc(mut self, to: (E, E), via: (E, E), ratio: E) -> Path {
        self.segs.push(Seg::Arc { to, via, ratio });
        self
    }

    /// Strokes only: no fill (`NoFill` 1).
    pub(in crate::stencil) fn open(mut self) -> Path {
        self.fill = false;
        self
    }

    /// Fills only: no line (`NoLine` 1).
    pub(in crate::stencil) fn unlined(mut self) -> Path {
        self.stroke = false;
        self
    }

    /// Hidden while `formula` is true.
    pub(in crate::stencil) fn hidden_when(mut self, formula: impl Into<String>) -> Path {
        self.hidden = Some(formula.into());
        self
    }

    /// A closed polygon through `points`, which comes back to its first.
    pub(in crate::stencil) fn polygon(points: Vec<(E, E)>) -> Path {
        let mut rest = points.into_iter();
        let Some((x, y)) = rest.next() else { return Path { segs: Vec::new(), fill: true, stroke: true, hidden: None } };
        let mut path = Path::from(x.clone(), y.clone());
        for (px, py) in rest {
            path = path.line(px, py);
        }
        path.line(x, y)
    }

    /// A closed polygon through shares of the box.
    pub(in crate::stencil) fn shares(points: &[(f64, f64)]) -> Path {
        Path::polygon(points.iter().map(|(x, y)| (w(*x), h(*y))).collect())
    }

    /// The ellipse about `centre` with the half axes `rx` and `ry`.
    pub(in crate::stencil) fn ellipse(centre: (E, E), rx: E, ry: E) -> Path {
        Path { segs: vec![Seg::Ellipse { centre, rx, ry }], fill: true, stroke: true, hidden: None }
    }

    /// The ellipse that fills the box.
    pub(in crate::stencil) fn full_ellipse() -> Path {
        Path::ellipse((w(0.5), h(0.5)), w(0.5), h(0.5))
    }
}
