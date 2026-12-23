//! Kani harness of whether two numbers of cells are one value.

/// `check::cells::close` (whether two numbers of cells are one value) for **every** finite number, the only numbers a value reads as: a number is one value with
/// itself, and none with a number that is no number; and numbers a ten-millionth of their size apart are not one value, where a hundredth of that is.
#[kani::proof]
fn a_number_is_one_value_with_itself_and_none_with_no_number() {
    use super::close;
    let a: f64 = kani::any();
    kani::assume(a.is_finite());
    assert!(close(a, a));
    assert!(!close(a, f64::NAN) && !close(f64::NAN, a));
    assert!(!close(1.0, 1.0 + 1.0e-7) && close(1.0, 1.0 + 1.0e-9) && !close(1.0e6, 1.0e6 + 0.1) && close(1.0e6, 1.0e6 + 1.0e-4));
    kani::cover!(a.abs() > 1.0e300, "a number near the largest");
}
