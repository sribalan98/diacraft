//! Which way the members of a list lie.

/// Which way the members of a list lie.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dir {
    /// One under the next (horizontal lanes).
    Down,
    /// Side by side (vertical lanes).
    Across,
}

impl Dir {
    pub fn number(self) -> f64 {
        match self {
            Dir::Down => 0.0,
            Dir::Across => 1.0,
        }
    }

    pub fn from_number(n: f64) -> Dir {
        if (n - 1.0).abs() < 0.5 { Dir::Across } else { Dir::Down }
    }

    /// The other way.
    pub fn turned(self) -> Dir {
        match self {
            Dir::Down => Dir::Across,
            Dir::Across => Dir::Down,
        }
    }
}
