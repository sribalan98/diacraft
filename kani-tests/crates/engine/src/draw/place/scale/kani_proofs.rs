//! Kani harnesses of a resize of several shapes: the factor of a stretch and the carry of a coordinate.

/// `scale::factor`, for **every** two lengths: a factor exactly when both are numbers and the old one is no shorter than a billionth (in size), and then never a
/// NaN, zero for a new length of zero (and for one so small beside the old that the quotient rounds to 0: a law of zero **exactly** for a zero length alone fails
/// there, on a quotient past the least number), and of the sign of the two lengths' signs together (the old box's sides may come in either order); it is an
/// infinity only for a stretch past the largest number, which the callers' `checked` refuses.
#[kani::proof]
fn a_stretch_has_a_factor_exactly_when_its_lengths_are_numbers_and_the_old_one_has_length() {
    let (old, new): (f64, f64) = (kani::any(), kani::any());
    let got = super::factor(old, new);
    let stretches = old.is_finite() && new.is_finite() && old.abs() >= 1.0e-9;
    assert!(got.is_some() == stretches);
    if let Some(f) = got {
        assert!(!f.is_nan());
        if new == 0.0 {
            assert!(f == 0.0);
        }
        assert!(f.is_sign_negative() == (new.is_sign_negative() != old.is_sign_negative()));
        kani::cover!(f.is_infinite(), "a stretch past the largest number");
        kani::cover!(f.is_finite() & (f != 0.0), "an ordinary stretch");
        kani::cover!((f == 0.0) & (new != 0.0), "a new length so small beside the old one that the factor rounds to 0");
    }
    kani::cover!(!stretches & old.is_finite() & new.is_finite(), "an old length too short to stretch");
}

/// `scale::carry`, for **every** finite old low edge, new low edge and scale: the old low edge goes to the new one exactly, so the joint box's fixed side does not
/// move by a rounding; and a coordinate that is no number stays none (a NaN is carried as one, never made a number).
#[kani::proof]
fn the_old_low_edge_is_carried_to_the_new_one_exactly() {
    let (old_low, new_low, scale): (f64, f64, f64) = (kani::any(), kani::any(), kani::any());
    kani::assume(old_low.is_finite() && new_low.is_finite() && scale.is_finite());
    assert!(super::carry(old_low, old_low, new_low, scale) == new_low);
    assert!(super::carry(f64::NAN, old_low, new_low, scale).is_nan());
}
