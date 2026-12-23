//! Why a presentation could not be written.

use std::fmt;

use diacraft_opc::WriteError;

use crate::{MAX_BYTES, MAX_SLIDES};

/// Why a presentation could not be written. The caller writes nothing to the disk until it has the whole file.
#[derive(Debug)]
pub enum Error {
    /// A deck of no slides.
    NoSlides,
    /// More than [`MAX_SLIDES`](crate::MAX_SLIDES) slides.
    TooManySlides,
    /// The slides added are not as many as the deck was started for.
    Unfinished,
    /// A picture with no bytes, or a page with no size.
    NoPicture,
    /// The file would pass [`MAX_BYTES`](crate::MAX_BYTES).
    TooLarge,
    /// The package could not be written.
    Package(WriteError),
}

impl fmt::Display for Error {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoSlides => out.write_str("a presentation needs at least one slide"),
            Self::TooManySlides => write!(out, "a presentation holds at most {MAX_SLIDES} slides"),
            Self::Unfinished => out.write_str("the slides are not as many as the presentation was started for"),
            Self::NoPicture => out.write_str("a slide has no picture"),
            Self::TooLarge => write!(out, "the presentation would be larger than {} MiB", MAX_BYTES / (1024 * 1024)),
            Self::Package(why) => fmt::Display::fmt(why, out),
        }
    }
}

impl std::error::Error for Error {}

impl From<WriteError> for Error {
    fn from(why: WriteError) -> Self {
        Self::Package(why)
    }
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/pptx/src/error/tests.rs"]
mod tests;
