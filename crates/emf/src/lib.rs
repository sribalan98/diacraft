//! DiaCraft EMF: a part of a page written as an Enhanced Metafile, so that a copy of shapes pastes into Windows programs as a vector picture at its true size.
//!
//! [`export_area`] draws the part of a page through the same walk the window uses (`diacraft_render`) onto [`EmfTarget`], the renderer's `Target`, so the picture
//! shows what the copy's PNG, SVG and PDF show, and its list of what was left out or drawn by a stand-in is theirs ([`Exported::skipped`]).
//!
//! **EMF+ Dual** (section I, [`EmfOptions::dual`], on by default and always on the clipboard): EMF+ records draw exact caps, joins and blends, and the GDI
//! records alone are the whole picture for a reader of plain EMF. **The GDI records** are plain EMF in twips on a reference device of 96 pixels to the inch, so
//! the same copy makes the same bytes everywhere. Lines but round, undashed ones are filled outlines and see-through fills are opaque pieces,
//! because the reference app's Ungroup drops geometric pens and some programs a clipped `EMR_ALPHABLEND`; text is text where it can be.
//! **Caps** ([`limits`]) lie inside DiaCraft's own reader's, are checked before the bytes they bound are made, and refuse the picture whole ([`Refusal`]).
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]

pub mod limits;

// Bound the checked ranges.
#[expect(clippy::cast_possible_truncation, reason = "the checked ranges and format bounds fit the fields")]
mod dual;
mod emf_area;
mod emf_options;
mod export;
mod gradient;
mod num;
mod path;
mod picture;
mod plus;
mod records;
mod refusal;
mod scene;

// Bound the record fields.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "the format bounds and checked ranges fit the record fields")]
mod target;
mod text;

pub use emf_area::EmfArea;
pub use emf_options::EmfOptions;
pub use export::{export_area, is_nothing_drawn};
pub use refusal::Refusal;

pub use crate::target::EmfTarget;
pub use diacraft_render::export::{ExportError, Exported, TextMode};

use export::NOTHING_DRAWN;

#[cfg(kani)]
#[path = "../../../kani-tests/crates/emf/src/lib/kani_proofs.rs"]
mod kani_proofs;
