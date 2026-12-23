//! The outlines a node can have.

mod leave;

pub use leave::CORNER_RADIUS;

/// The outline of a node.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Outline {
    #[default]
    Box,
    Rounded,
    Ellipse,
    Diamond,
    Triangle,
    Trapezoid,
    TrapezoidDown,
    Parallelogram,
    Hexagon,
    Octagon,
    ArrowRight,
    ArrowLeft,
}

/// A point of an outline in shares of the node's box, y up.
pub type Share = (f64, f64);

impl Outline {
    /// The corners, from the first, the way round that has the inside on the left. An ellipse has none.
    pub fn corners(self) -> &'static [Share] {
        match self {
            Outline::Box | Outline::Rounded => &[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)],
            Outline::Ellipse => &[],
            Outline::Diamond => &[(0.5, 0.0), (1.0, 0.5), (0.5, 1.0), (0.0, 0.5)],
            Outline::Triangle => &[(0.0, 0.0), (1.0, 0.0), (0.5, 1.0)],
            Outline::Trapezoid => &[(0.0, 0.0), (1.0, 0.0), (0.75, 1.0), (0.25, 1.0)],
            Outline::TrapezoidDown => &[(0.25, 0.0), (0.75, 0.0), (1.0, 1.0), (0.0, 1.0)],
            Outline::Parallelogram => &[(0.0, 0.0), (0.75, 0.0), (1.0, 1.0), (0.25, 1.0)],
            Outline::Hexagon => &[(0.25, 0.0), (0.75, 0.0), (1.0, 0.5), (0.75, 1.0), (0.25, 1.0), (0.0, 0.5)],
            Outline::Octagon => &[(0.25, 0.0), (0.75, 0.0), (1.0, 0.25), (1.0, 0.75), (0.75, 1.0), (0.25, 1.0), (0.0, 0.75), (0.0, 0.25)],
            Outline::ArrowRight => &[(0.0, 0.25), (0.6, 0.25), (0.6, 0.0), (1.0, 0.5), (0.6, 1.0), (0.6, 0.75), (0.0, 0.75)],
            Outline::ArrowLeft => &[(1.0, 0.75), (0.4, 0.75), (0.4, 1.0), (0.0, 0.5), (0.4, 0.0), (0.4, 0.25), (1.0, 0.25)],
        }
    }

    /// The outline a `y:Shape` of `kind` has, and whether it is what the format draws. A kind that has no outline of its own is the box.
    pub(crate) fn of(kind: &str) -> (Outline, bool) {
        match kind {
            "rectangle" => (Outline::Box, true),
            // The radius is not documented, and the difference is small enough to say nothing of it.
            "roundrectangle" => (Outline::Rounded, true),
            "ellipse" => (Outline::Ellipse, true),
            "diamond" => (Outline::Diamond, true),
            "triangle" => (Outline::Triangle, true),
            "trapezoid" => (Outline::Trapezoid, true),
            "trapezoid2" => (Outline::TrapezoidDown, true),
            "parallelogram" => (Outline::Parallelogram, false),
            "hexagon" => (Outline::Hexagon, false),
            "octagon" => (Outline::Octagon, false),
            "fatarrow" => (Outline::ArrowRight, false),
            "fatarrow2" => (Outline::ArrowLeft, false),
            _ => (Outline::Box, false),
        }
    }
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/graphml/src/outline/tests.rs"]
mod tests;
