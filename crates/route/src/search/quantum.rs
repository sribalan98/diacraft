//! Costs compared in billionths.

/// Costs are compared in units of a billionth, so that sums made in another order are the same cost.
pub(super) const QUANTUM: f64 = 1.0e9;

/// The cost `x` in billionths.
#[expect(clippy::cast_possible_truncation, reason = "a quantised cost saturates at i64's range")]
pub(super) fn quant(x: f64) -> i64 {
    (x * QUANTUM).round() as i64
}
