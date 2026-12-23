//! A page of a document drawn to premultiplied RGBA pixels on `vello_cpu`, or onto any other [`Target`].
//!
//! [`Renderer::render`] takes a document, a page and a [`View`] and returns a [`Rendered`]: the pixels, and what the frame left out
//! or drew by a stand-in ([`Skipped`]), counted and never dropped. A frame draws what the file saved and recalculates nothing
//! (`read.rs`), so drawing never changes a document. Every frame has a budget ([`Limits`]), so a hostile page costs bounded time and
//! memory, and a frame is the same bytes at any thread count ([`Parallel`]).
//!
//! `docs/architecture.md`, "Rendering", gives the coordinates, what draws, the targets, the thin-line rule and the budgets; "Threads"
//! gives a frame on several threads.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]
#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "pixel sizes from f64 keep their clamps and range checks, and colour channels are clamped to 0 to 255"
)]

mod cells;
pub(crate) mod frames;
mod lettering;
pub(crate) mod output;
pub(crate) mod painting;

#[cfg(not(test))]
mod fault;
#[cfg(not(test))]
mod tally;

pub use cells::design_sketch::{DECOR_ROW, design_mark, is_plain_ground};
pub use cells::geometry::{geom_rows, geom_rows_worked};
pub use diacraft_fonts::Face;
pub use diacraft_text::{GlyphRun, Laid, Line, PlacedGlyph};
pub use frames::clock::Clock;
pub use lettering::face::{FaceReader, GenericFamily, generic_family, with_face_reader};
pub use painting::fill::custom_pattern::{TilePicture, TileRepeat, fill_tile_picture};
pub use painting::line::corners::round_corners;
pub use painting::line::custom_end::{END_PAINT_OWN, END_PAINT_ROW, END_ROW};
pub use painting::line::dash::line_pattern_lengths;
pub use painting::line::dash_styles::{BUTT, DASH_ROW, DASH_STYLES, DashStyle, ROUND, dash_style};
pub use painting::line::ends::line_end_reach;
pub use painting::line::points::{for_stroker, without_points};
pub use painting::picture::bmp::{le32, no_visible_pixels};
pub use painting::picture::metafile::bez_of;

pub use cells::read::{UNSAVED_STEPS, Val as CellValue, read_cell, read_cell_within};
pub use cells::worked::WorkedCache;
pub use frames::limits;
pub use frames::limits::{Cancel, Limits};
pub use frames::par::record::{Node, Op, Recorder, Recording};
pub use frames::par::{MAX_THREADS, ParStats, Parallel, default_threads};
pub use frames::rendered::Rendered;
pub use frames::renderer::{PageId, Renderer};
pub use frames::skips::{SkipKind, Skipped, merge_skipped};
pub use frames::view::{View, page_paper_size};
pub use lettering::shape_text::ShapeText;
pub use lettering::text::{TextFit, TextMeasurer, with_text_measurer};
pub use output::{export, print};
pub use painting::effects::gray::gray_pixmap;
pub use painting::effects::soft::{blurred_pixels, ink_bounds};
pub use painting::picture::pixels_decode;
pub use painting::target::{Gradient, GradientKind, GradientStop, Layer, LayerPixels, Paint, Refused, ShapeLabel, Target, TextRun, TextSource};
pub use vello_cpu::Pixmap;

use crate::cells::read::eval_ctx;

#[cfg(test)]
#[path = "../../../unit-tests/crates/render/src/lib/fault.rs"]
mod fault;

#[cfg(test)]
#[path = "../../../unit-tests/crates/render/src/lib/tally.rs"]
mod tally;

#[cfg(test)]
#[path = "../../../unit-tests/crates/render/src/lib/tests.rs"]
mod tests;

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../unit-tests/crates/render/test_support.rs"]
pub mod test_support;

#[cfg(kani)]
#[path = "../../../kani-tests/crates/render/src/lib/kani_proofs.rs"]
mod kani_proofs;
