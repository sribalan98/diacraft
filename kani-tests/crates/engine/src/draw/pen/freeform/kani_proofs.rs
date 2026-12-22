//! Kani harnesses of a Freeform curve: the knots of its `NURBSTo` row.

/// `pen::freeform::knot` (the knots of the `NURBSTo` row of a composite of `pieces` cubics) for **every** place and count of up to the most cubics a stroke is
/// made of (`MAX_CUBICS`): 0 at the first four places, `pieces` at place `3 pieces + 1`, and between them each whole number `k` at the three places `3k + 1` to `3k + 3`, so that the
/// knots never go down and each from 1 to `pieces - 1` comes three times. The quotient by 3 is stated by products.
#[kani::proof]
fn a_freeform_curves_knots_are_zero_four_times_then_each_whole_number_three_times_then_the_count() {
    use super::{MAX_CUBICS, knot};
    let (i, pieces): (usize, usize) = (kani::any(), kani::any());
    kani::assume(pieces >= 1 && pieces <= MAX_CUBICS && i <= 3 * pieces + 1);
    let got = knot(i, pieces);
    if i < 4 {
        assert!(got == 0.0);
    } else if i == 3 * pieces + 1 {
        assert!(got == pieces as f64);
    } else {
        let k: usize = kani::any();
        kani::assume(k <= MAX_CUBICS && 3 * k < i && i <= 3 * k + 3);
        assert!(got == k as f64 && k >= 1 && k < pieces);
    }
    if i < 3 * pieces + 1 {
        assert!(knot(i, pieces) <= knot(i + 1, pieces));
    }
    kani::cover!((got == 1.0) & (i == 6), "the last place of the first whole number");
}
