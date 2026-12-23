//! Kani proof of [`sign`], which is all the search's `forced_bends` reads of its two numbers, for **every** number: it is odd and three-valued
//! with its dead band.

use super::{DIRS, Dir, EPS, sign};

pub(super) fn any_dir() -> Dir {
    let i: usize = kani::any();
    kani::assume(i < 4);
    DIRS[i]
}

/// The sign of any number (NaN, the infinities, the zeros and the subnormals included): -1, 0 or 1; 1 exactly above the dead band, -1 exactly below it, 0
/// for NaN; and the sign of the negated number is the negated sign. So a quarter turn of the plane, `(dx, dy)` to `(-dy, dx)`, turns the signs alike.
#[kani::proof]
fn the_sign_of_a_number_is_odd_and_three_valued_with_its_dead_band() {
    let v: f64 = kani::any();
    let s = sign(v);
    assert!((s == -1) | (s == 0) | (s == 1));
    assert!((s == 1) == (v > EPS));
    assert!((s == -1) == (v < -EPS));
    if v.is_nan() {
        assert!(s == 0);
    }
    assert!(sign(-v) == -s);
    kani::cover!((s == 0) & (v != 0.0) & !v.is_nan(), "a number inside the dead band");
}
