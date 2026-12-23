//! A way along an axis.

/// The four ways, in the order of [`Dir::index`].
pub const DIRS: [Dir; 4] = [Dir::Right, Dir::Up, Dir::Left, Dir::Down];

/// A way along an axis.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Dir {
    Right,
    Up,
    Left,
    Down,
}

impl Dir {
    pub const fn index(self) -> usize {
        match self {
            Dir::Right => 0,
            Dir::Up => 1,
            Dir::Left => 2,
            Dir::Down => 3,
        }
    }

    pub const fn from_index(i: usize) -> Dir {
        match i & 3 {
            0 => Dir::Right,
            1 => Dir::Up,
            2 => Dir::Left,
            _ => Dir::Down,
        }
    }

    pub const fn opposite(self) -> Dir {
        Dir::from_index(self.index() + 2)
    }

    /// The unit step along the way.
    pub const fn vector(self) -> (f64, f64) {
        match self {
            Dir::Right => (1.0, 0.0),
            Dir::Up => (0.0, 1.0),
            Dir::Left => (-1.0, 0.0),
            Dir::Down => (0.0, -1.0),
        }
    }

    /// Whether the way runs along the x axis.
    pub const fn is_level(self) -> bool {
        matches!(self, Dir::Right | Dir::Left)
    }
}

#[cfg(kani)]
#[path = "../../../../kani-tests/crates/route/src/geom/dir/kani_k9.rs"]
mod kani_k9;
