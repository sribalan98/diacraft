//! A page setting cell as a small whole number.

use crate::draw::read::Reader;
use diacraft_doc::SheetRef;

/// A cell of a whole number from 0 to 255, or 0.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "the number is checked from 0 to 255 before rounding")]
pub(super) fn small(reader: &Reader<'_>, sheet: &SheetRef, name: &str) -> u8 {
    let v = reader.number(sheet, name);
    if v.is_finite() && (0.0..=255.0).contains(&v) { v.round() as u8 } else { 0 }
}
