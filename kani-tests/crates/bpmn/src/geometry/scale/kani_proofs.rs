//! A place of a diagram on the page stays finite and inside the margin.

use super::{MARGIN, across};
use crate::limits::MAX_COORDINATE;

/// A place no farther out than the reader takes, and no less than the least of its diagram, is a finite place on the page, no nearer its edge than the margin.
#[kani::proof]
fn a_place_is_finite_and_inside_the_margin() {
    let (x, least, units): (f64, f64, f64) = (kani::any(), kani::any(), kani::any());
    kani::assume(x.abs() <= MAX_COORDINATE && least.abs() <= MAX_COORDINATE && least <= x);
    kani::assume((1.0..=10_000.0).contains(&units));
    let place = across(x, least, units);
    assert!(place.is_finite() && place >= MARGIN);
    kani::cover!(place > MARGIN, "away from the edge");
    kani::cover!(x == least, "at the edge");
}
