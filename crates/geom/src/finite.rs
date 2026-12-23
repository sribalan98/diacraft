//! A number that may not be one, read as a number.

/// `v` when it is finite, else 0: for a value that may be no number at all, such as a cell of a hostile file.
pub fn finite_or_zero(v: f64) -> f64 {
    if v.is_finite() { v } else { 0.0 }
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/geom/src/finite/tests.rs"]
mod tests;
