//! Kani proofs that a finite point is near one box exactly when it is within a finite reach of 0 or more on both axes ([`near_box`]), and of the
//! shortest portion of an edge of length 1, open or closed, with no point on it or two at any 256ths ([`least_portion`]).

use super::*;

/// A nonempty box, arbitrary finite point coordinates and a nonnegative finite reach.
#[kani::proof]
fn connection_point_box_includes_its_expanded_boundary() {
    let (x, y, reach): (f64, f64, f64) = kani::any();
    kani::assume(x.is_finite() && y.is_finite() && reach.is_finite() && reach >= 0.0);
    let found = near_box(&Rect::new(-1.0, -2.0, 1.0, 2.0), Point::new(x, y), reach);
    assert_eq!(found, x.abs() <= 1.0 + reach && y.abs() <= 2.0 + reach);
    kani::cover!((reach == 1.0) & (x == -2.0) & (y == 3.0) & found, "expanded corner included");
    kani::cover!(!found & (x.abs() <= 1.0), "outside on the vertical axis");
    kani::cover!(!found & (y == 0.0), "outside on the horizontal axis");
}

/// Two points on a grid of 256 ticks. With no point the whole length is the portion.
#[kani::proof]
#[kani::unwind(4)]
fn connection_point_least_portion_includes_the_end_or_wrap_gaps() {
    let (first, last): (u8, u8) = kani::any();
    kani::assume(first <= last);
    let closed: bool = kani::any();
    let (a, b) = (u16::from(first), u16::from(last));
    let ends = if closed { 256 - (b - a) } else { a.min(256 - b) };
    let points = [f64::from(first) / 256.0, f64::from(last) / 256.0];
    let gap = least_portion(1.0, closed, &points);
    assert_eq!(gap * 256.0, f64::from(ends.min(b - a)));
    assert_eq!(least_portion(1.0, closed, &[]), 1.0);
    kani::cover!(closed & (ends < b - a) & (gap > 0.0), "wrap gap is shortest");
    kani::cover!(!closed & (ends < b - a) & (gap > 0.0), "end gap is shortest");
    kani::cover!((a == b) & (gap == 0.0), "coincident points have zero gap");
}
