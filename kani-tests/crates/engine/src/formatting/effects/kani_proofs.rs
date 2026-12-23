//! Kani harnesses of a gradient's angle: the radians a cell holds of an angle within a turn.

/// `formatting::radians_within_turn` (`shape.gradient`'s angle as the radians the cell holds, of the angle within a turn that the remainder by 360 leaves) for
/// **every** finite angle within a turn either way: a number of at most a turn, of the angle's sign or 0, and **0 is never minus 0** (a cell's text of it is `0`); an angle of
/// less than half a billionth of a radian is 0 and one of more is not.
#[kani::proof]
fn an_angle_within_a_turn_is_written_as_radians_to_nine_places_and_never_as_minus_zero() {
    use super::radians_within_turn;
    let t: f64 = kani::any();
    kani::assume(t.is_finite() && t.abs() < 360.0);
    let r = radians_within_turn(t);
    assert!(r.is_finite() && r.abs() <= 6.283_185_308);
    assert!(r != 0.0 || r.is_sign_positive(), "a zero is plus zero");
    assert!(r == 0.0 || ((r > 0.0) == (t > 0.0)));
    if t.abs() <= 2.86e-8 {
        assert!(r == 0.0);
    }
    if t.abs() >= 2.87e-8 {
        assert!(r != 0.0);
    }
    kani::cover!((r == 0.0) & (t < 0.0), "a small angle below 0");
    kani::cover!(r < -6.28, "nearly a turn below 0");
}
