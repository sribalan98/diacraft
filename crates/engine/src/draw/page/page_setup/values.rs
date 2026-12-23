//! The whole-number and near-value checks of a page setup.

use super::SAME;

/// A whole number from 0 to `u32::MAX`, if `v` is one.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "the number is checked whole from 0 to u32::MAX")]
pub(super) fn whole(v: f64) -> Option<u32> {
    (v.is_finite() && v >= 0.0 && v <= f64::from(u32::MAX) && (v - v.round()).abs() < SAME).then(|| v.round() as u32)
}

pub(super) fn is(v: f64, n: f64) -> bool {
    (v - n).abs() < 0.5
}
