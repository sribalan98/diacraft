//! Kani harnesses of a move off a page break.

/// `relayout::off_breaks` (how far a shape's extent along an axis moves off a page break) for **every** extent of finite ends in order, on a page of
/// three sheets (breaks at 10 and 20, the sheets from 0 to 30, half a unit of margin): no move exactly when no break runs across it; a move puts it across no break and on the sheets;
/// an extent a sheet holds beside the break with its margin is always moved, and one longer than a sheet never is.
#[kani::proof]
#[kani::unwind(4)]
fn a_shape_moved_off_a_page_break_lies_on_one_sheet_and_one_that_fits_on_a_sheet_is_moved() {
    use super::{TOUCH, off_breaks};
    const BREAKS: [f64; 2] = [10.0, 20.0];
    let (lo, hi): (f64, f64) = (kani::any(), kani::any());
    kani::assume(lo.is_finite() && hi.is_finite() && lo <= hi);
    let across = |a: f64, b: f64| BREAKS.iter().any(|&c| a + TOUCH < c && c < b - TOUCH);
    let got = off_breaks(lo, hi, &BREAKS, (0.0, 30.0), 0.5);
    let was_across = across(lo, hi);
    assert!((got == Some(0.0)) == !was_across);
    if let Some(d) = got
        && d != 0.0
    {
        let (a, b) = (lo + d, hi + d);
        assert!(!across(a, b) && a >= -TOUCH && b <= 30.0 + TOUCH);
    }
    if hi - lo <= 9.4 {
        assert!(got.is_some());
    }
    if was_across && hi - lo > 10.0 + 1.0e-5 {
        assert!(got.is_none());
    }
    let (back, on) = (got.is_some_and(|d| d < 0.0), got.is_some_and(|d| d > 0.0));
    kani::cover!(back, "moved back");
    kani::cover!(on, "moved on");
    kani::cover!(got.is_none() & was_across, "too long for a sheet");
}
