//! Kani proof that a whole number of eighths of a unit, the ruler's smallest pitch, is counted exactly ([`times_in`]), from 1 to `u32::MAX`.

use super::super::times_in;
use super::*;

/// [`times_in`] of the ruler's eighth of a unit ([`BASE_PITCH`]), for **every** whole count `m` from 1 to `u32::MAX`: `m` eighths are `m` times an eighth, exactly.
#[kani::proof]
fn every_whole_count_of_eighths_is_counted_exactly() {
    let m: u32 = kani::any();
    kani::assume(m >= 1);
    assert!(times_in(BASE_PITCH, f64::from(m) * BASE_PITCH) == Some(m));
    kani::cover!(m == u32::MAX, "the largest count");
}
