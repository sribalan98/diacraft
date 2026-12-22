//! Writes a presentation (`.pptx`): one wide slide for each page of a drawing, with the page's name as its title and the page's picture under it.
//!
//! The rules are. This crate knows nothing of a drawing: the caller gives it names, sizes, finished PNGs and the document's properties, one slide at a time, so
//! no more than one page is ever held as pixels. It reads no clock: the same input gives the same bytes.
//!
//! * `xml`: the parts that are the same in every deck, and the lists of slides.
//! * `slide`: a slide, its title and where its picture sits.
//! * `properties`: the three parts of document properties.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]
#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "slide lengths are clamped and property whole numbers are checked"
)]

mod deck;
mod error;
mod parts;
mod properties;
mod slide;
mod xml;

pub use deck::{Deck, MAX_BYTES, MAX_SLIDES, SLIDE_HEIGHT, SLIDE_WIDTH};
pub use error::Error;
pub use properties::{CustomKind, CustomProperty, Properties};
pub use slide::Slide;

use parts::Parts;

#[cfg(test)]
#[path = "../../../unit-tests/crates/pptx/src/lib/tests.rs"]
mod tests;
