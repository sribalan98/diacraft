//! DiaCraft text layout: a shape's runs, with the formats the caller resolved from its ShapeSheet, laid out as the specs say
//! into lines of positioned glyphs.
//!
//! [`lay_out`] is the entry point and lists the steps. It takes the runs, the block's format, the block's width and a
//! [`FontDb`](diacraft_fonts::FontDb), and gives a [`Laid`] in the block's own frame. It draws nothing: the renderer draws what [`Laid`]
//! holds. A field's displayed characters are a run like any other: the field is not evaluated here. **Hostile input.** Text,
//! formats and font names come from a drawing, so every size is capped ([`limits`]), every number is checked, and the work grows linearly
//! with the text: the line breaker, the shaper and the search for a face are tested by counts of their work ([`work`]), and the whole layout
//! by a bound that only a hang reaches. A cluster is never split across faces, no layout recurses, and nothing here panics.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]

pub mod limits;

mod bidi;
mod breaking;
mod bullet;
mod emit;
mod formats;
mod hash_input;
mod laid;
mod layout;
mod model;
mod place;
mod prepare;
mod shape;
mod shown;
#[cfg(not(any(test, feature = "test-support")))]
mod test_support;
mod vertical;

pub use hash_input::hash_input;
pub use laid::{Background, Decoration, DecorationKind, GlyphRun, Laid, Line, Note, PlacedGlyph};
pub use layout::lay_out;
pub use model::{BlockFormat, CharFormat, ParaFormat, Rgba, Run, TabStop, style};
pub use shown::ShownText;
pub use test_support::work;

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../unit-tests/crates/text/test_support.rs"]
pub mod test_support;

#[cfg(kani)]
#[path = "../../../kani-tests/crates/text/src/lib/kani_proofs.rs"]
mod kani_proofs;
