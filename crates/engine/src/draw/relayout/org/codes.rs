//! The reference's shape type codes for positions.

use super::REFERENCE_KINDS;
use crate::draw::read::Reader;
use diacraft_doc::{ShapeRef, SheetRef};

/// The kind a `User.ShapeType` code names: [`REFERENCE_KINDS`] for a whole number from 0 to 6, `Position` for any other ((2)).
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "the code is checked whole from 0 to 6")]
pub fn kind_of_code(code: f64) -> &'static str {
    if code.fract() == 0.0 && (0.0..=6.0).contains(&code) { REFERENCE_KINDS.get(code as usize).copied().unwrap_or("Position") } else { "Position" }
}

/// A whole number of a shape's cell from 0 to 255, or 0.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "the number is checked from 0 to 255 before rounding")]
pub(super) fn code_of(reader: &Reader<'_>, at: &ShapeRef) -> u8 {
    let v = reader.number(&SheetRef::Shape(at.clone()), "ShapePlaceStyle");
    if v.is_finite() && (0.0..=255.0).contains(&v) { v.round() as u8 } else { 0 }
}
