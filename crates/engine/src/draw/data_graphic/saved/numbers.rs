//! The numbers a saved data graphic is read by: an item's number and a point.

use super::super::definition::{Horizontal, Position, Vertical};
use super::MAX_NUMBER;

/// A whole number from 1 to [`MAX_NUMBER`] that `text` writes.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "the number is checked whole from 1 to MAX_NUMBER (1,000,000,000)")]
pub(in crate::draw::data_graphic) fn item_number(text: &str) -> Option<u32> {
    let n = diacraft_calc::parse_decimal(text.trim())?;
    (n.fract() == 0.0 && n >= 1.0 && n <= f64::from(MAX_NUMBER)).then_some(n as u32)
}

/// A point `PNT(horizontal, vertical)` in the values.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "the value is checked whole from 0 to 6")]
pub(super) fn point(text: &str) -> Option<Position> {
    let inner = text.trim().strip_prefix("PNT(")?.strip_suffix(')')?;
    let (h, v) = inner.split_once(',')?;
    let value = |t: &str| {
        let n = diacraft_calc::parse_decimal(t.trim())?;
        (n.fract() == 0.0 && (0.0..=6.0).contains(&n)).then_some(n as u64)
    };
    Some(Position { horizontal: Horizontal::from_value(value(h)?)?, vertical: Vertical::from_value(value(v)?)? })
}
