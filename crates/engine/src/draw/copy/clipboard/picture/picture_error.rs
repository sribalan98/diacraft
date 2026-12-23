//! Why a picture was not made.

use std::fmt;

/// Why a picture was not made.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PictureError {
    /// The shapes draw nothing.
    Nothing,
    /// The picture is past a bound on its size.
    TooLarge(String),
    /// The picture was not finished in its time.
    TooSlow(String),
    /// Drawing or writing it failed.
    Failed(String),
}

impl fmt::Display for PictureError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PictureError::Nothing => write!(f, "the shapes draw nothing"),
            PictureError::TooLarge(why) => write!(f, "the picture is too large: {why}"),
            PictureError::TooSlow(why) => write!(f, "the picture took too long to draw: {why}"),
            PictureError::Failed(why) => write!(f, "the picture could not be made: {why}"),
        }
    }
}

impl std::error::Error for PictureError {}
