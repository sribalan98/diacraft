//! Kani proofs of the bucket a coordinate falls in ([`bucket_of`]), for **every** number: NaN, or a cell of no size, gives the middle bucket; and no
//! bucket is past 2^41 either way for any cell the buckets are made with, so the difference of two never overflows. `buckets/kani_k9.rs` proves the
//! outermost buckets and the order, for fixed cells.

use super::super::kani_k9::{LARGEST_CELL, SMALLEST_CELL};
use super::bucket_of;

/// NaN, or a cell that is NaN, not above 0 or not finite, with anything beside it, is bucket 0.
#[kani::proof]
fn a_nan_or_a_cell_of_no_size_is_the_middle_bucket() {
    let (v, cell): (f64, f64) = (kani::any(), kani::any());
    kani::assume(v.is_nan() | cell.is_nan() | (cell <= 0.0) | cell.is_infinite());
    assert!(bucket_of(v, cell) == 0);
    kani::cover!(!v.is_nan() & (cell == 0.0), "a number on a cell of no size");
}

/// For any number and any cell the buckets are made with: the bucket is within 2^41 of 0 either way (the limit over the smallest cell is 10^12, below
/// 2^40), so the difference of two buckets and that difference plus one never overflow.
#[kani::proof]
fn with_a_cell_the_buckets_are_made_with_no_bucket_is_past_2_to_the_41() {
    let (v, cell): (f64, f64) = (kani::any(), kani::any());
    kani::assume((cell >= SMALLEST_CELL) & (cell <= LARGEST_CELL));
    let b = bucket_of(v, cell);
    assert!(b.unsigned_abs() <= 1 << 41);
    kani::cover!(b.unsigned_abs() > 1 << 39, "a bucket far out");
}
