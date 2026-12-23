//! What this crate's tests and the crates above use that the program does not: the number text, a cell's attributes, the reader that makes every
//! key collide, and the doors of the codec that keep every part's tree or nothing of it.

pub use crate::model::decode::seams::{check_decodes, check_decodes_from, decode_held};
pub use crate::model::encode::seams::encode_held;
pub use crate::model::save::seams::{encode_for_save, grown_bytes_until, preflight};

use diacraft_doc::Cell;

use crate::SheetReader;
use crate::build::{Attrs, attrs_of};
use crate::sheet::read::Shared;

impl SheetReader {
    /// This reader, **sharing, with every key the same**: what finds the candidates for a unit finds all of them, so that only the comparison (`==`) and the room of a key
    /// ([`BUCKET_MAX`](crate::model::BUCKET_MAX) units) decide what is shared. It is for the tests that say a key never proves two units one.
    #[doc(hidden)]
    #[must_use]
    pub fn with_colliding_keys(mut self) -> SheetReader {
        self.shared = Some(Shared::with_key_mask(0));
        self
    }
}

/// An `f64` as text that reads back as the same bits: Rust's shortest form, in the exponent form where the plain digits would run long, and the
/// tokens `NaN`, `INF` and `-INF` for a value that is not finite.
pub fn f64_text(x: f64) -> String {
    if x.is_nan() {
        "NaN".to_owned()
    } else if x.is_infinite() {
        if x > 0.0 { "INF".to_owned() } else { "-INF".to_owned() }
    } else {
        let magnitude = x.abs();
        if magnitude >= 1e16 || (magnitude != 0.0 && magnitude < 1e-6) { format!("{x:e}") } else { format!("{x}") }
    }
}

/// The `f64` that `text` is: what [`f64_text`] writes, and no other spelling (no `inf`, `nan`, hex, blanks or underscores, which Rust's own reading
/// would take or refuse in ways a file must not depend on).
pub fn parse_f64(text: &str) -> Option<f64> {
    match text {
        "NaN" => return Some(f64::NAN),
        "INF" => return Some(f64::INFINITY),
        "-INF" => return Some(f64::NEG_INFINITY),
        _ => {}
    }
    if text.is_empty() || !text.bytes().all(|b| b.is_ascii_digit() || matches!(b, b'.' | b'+' | b'-' | b'e' | b'E')) {
        return None;
    }
    text.parse::<f64>().ok().filter(|n| n.is_finite())
}

/// Whether a cell can be written as attributes alone: it has no text and no child of its own (`Cell::extra`). A cell that has any cannot be
/// written as the attributes of [`cell_attrs`] without losing what is inside it.
#[must_use]
pub fn fits_attributes(cell: &Cell) -> bool {
    cell.extra.is_none()
}

/// A `Cell`'s attributes but its name: `V`, `U`, `E`, `F`, then the rest. **For the attributes of a cell given as an element, which may hold text, use [`element_attrs`](crate::build::element_attrs)**: a cell
/// whose value is the text of its element has no `V`.
#[must_use]
pub fn cell_attrs(c: &Cell) -> Attrs {
    attrs_of(c, true)
}
