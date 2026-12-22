//! Why a list is no list of isometric angles.

use super::{ANGLE_LIMIT, MAX_ANGLES};

/// Why a list is no list of isometric angles.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum NotAngles {
    /// There are more than [`MAX_ANGLES`]: how many.
    TooMany(usize),
    /// An entry, by its place from 1, that is no number from -360 to 360, as it was given.
    NotOne { place: usize, given: String },
}

impl std::fmt::Display for NotAngles {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            NotAngles::TooMany(n) => write!(f, "{n} isometric angles are given and at most {MAX_ANGLES} are taken"),
            NotAngles::NotOne { place, given } if given.is_empty() => {
                write!(f, "isometric angle {place} is empty: give numbers of degrees from -{ANGLE_LIMIT} to {ANGLE_LIMIT}, separated by commas")
            }
            NotAngles::NotOne { place, given } => {
                write!(f, "isometric angle {place} is `{given}`, not a number of degrees from -{ANGLE_LIMIT} to {ANGLE_LIMIT}")
            }
        }
    }
}
