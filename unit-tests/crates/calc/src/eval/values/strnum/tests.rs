use super::*;

#[test]
fn a_number_joined_to_text_has_sixteen_significant_digits() {
    assert_eq!(format!("x{}", format_number(1.0 / 3.0)), "x0.3333333333333333");
}

#[test]
fn a_number_outside_the_plain_range_prints_with_an_exponent() {
    assert_eq!(format_number(1e-4 / 7.0), "1.428571428571429E-5");
    assert_eq!(format_number(1e-4), "0.0001");
    assert_eq!(format_number(1e15), "1E15");
}
