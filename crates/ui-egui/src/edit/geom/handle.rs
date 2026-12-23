//! The eight handles of a 2-D shape's box, going round it from the upper left.

use super::P;

/// The eight handles of a 2-D shape's box, going round it from the upper left.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Handle {
    NorthWest,
    North,
    NorthEast,
    East,
    SouthEast,
    South,
    SouthWest,
    West,
}

impl Handle {
    /// Where the handle is on the box `lo` to `hi`.
    pub fn at(self, lo: P, hi: P) -> P {
        let (mx, my) = ((lo.0 + hi.0) / 2.0, (lo.1 + hi.1) / 2.0);
        match self {
            Handle::NorthWest => (lo.0, hi.1),
            Handle::North => (mx, hi.1),
            Handle::NorthEast => (hi.0, hi.1),
            Handle::East => (hi.0, my),
            Handle::SouthEast => (hi.0, lo.1),
            Handle::South => (mx, lo.1),
            Handle::SouthWest => (lo.0, lo.1),
            Handle::West => (lo.0, my),
        }
    }

    /// Which edges the handle moves: (x: -1 the left edge, 1 the right, 0 neither; y: -1 the bottom edge, 1 the top).
    pub fn edges(self) -> (i8, i8) {
        match self {
            Handle::NorthWest => (-1, 1),
            Handle::North => (0, 1),
            Handle::NorthEast => (1, 1),
            Handle::East => (1, 0),
            Handle::SouthEast => (1, -1),
            Handle::South => (0, -1),
            Handle::SouthWest => (-1, -1),
            Handle::West => (-1, 0),
        }
    }

    /// Whether the handle is at a corner.
    pub(crate) fn is_corner(self) -> bool {
        let (x, y) = self.edges();
        x != 0 && y != 0
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/edit/geom/handle/tests.rs"]
mod tests;
