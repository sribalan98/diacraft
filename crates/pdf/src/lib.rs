//! DiaCraft PDF export: a page of a document written as a vector PDF.
//!
//! [`export_page`] draws a page through the same walk the window uses (`diacraft_render`) onto a `Target` over `craft-pdf`'s Krilla, so the file shows what the
//! window shows, with the window's list of what was left out or drawn by a stand-in ([`Exported::skipped`]). The page is its own size, at 72 points to the inch.
//! **The file holds** paths in points, shadings, clipping paths, image XObjects and the paper ([`PdfOptions::paper`]), never the grid, rulers, guides, selection
//! or the shapes of a hidden layer. **Text is text where the font allows it** (`text.rs`), so that it can be selected, searched and copied and looks as laid out
//! on any machine; else outlines ([`TextMode::AsOutlines`] asks for outlines). **Effects** are drawn, a blur as a soft mask (`target/soft.rs`).
//! **Hostile input.** The walk bounds the shapes, rows, glyphs and time (`diacraft_render::export::export_limits`); a path is checked against the coordinates a
//! PDF may hold, and one that reaches far past the page is cut to it or left out and counted; the export runs under `craft-pdf`'s guard, so that a panic in the
//! writer is an error and not a crash; and a picture or a font the writer could not take fails the export instead of vanishing.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]
#![allow(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    reason = "PDF writes coordinates and sizes as f32 and its sample counts are bounded"
)]

mod failure;
mod pdf_options;
mod print;
mod target;
mod text;

pub use crate::print::{PrintOptions, Printed, export_sheets};
pub use diacraft_render::export::{ExportError, Exported, TextMode};
pub use pdf_options::{POINTS_PER_INCH, PdfOptions, export_area, export_page, export_page_within};

use craft_pdf::write::backend as krilla;
use failure::Failure;

#[cfg(kani)]
#[path = "../../../kani-tests/crates/pdf/src/lib/kani_proofs.rs"]
mod kani_proofs;
