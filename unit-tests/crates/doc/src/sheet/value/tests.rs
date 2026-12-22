use super::*;

#[test]
fn a_number_is_rounded_to_nine_places() {
    assert_eq!(round9(0.1 + 0.2), 0.3);
    assert_eq!(round9(120.30000000000001 / 100.0), 1.203);
    assert_eq!(round9(1.0 / 3.0), 0.333_333_333);
    assert_eq!(round9(-2.5), -2.5);
    assert_eq!(round9(1e300), 1e300);
}

#[test]
fn what_is_no_number_rounds_to_zero_and_so_does_minus_zero() {
    for n in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -0.0, -1e-12] {
        assert_eq!(round9(n).to_bits(), 0.0_f64.to_bits(), "{n}");
    }
}

#[test]
fn a_number_is_rounded_to_six_places() {
    assert_eq!(round6(0.1 + 0.2), 0.3);
    assert_eq!(round6(120.30000000000001 / 100.0), 1.203);
    assert_eq!(round6(1.0 / 3.0), 0.333_333);
    assert_eq!(round6(-2.5), -2.5);
    assert_eq!(round6(1e303), 1e303);
}

#[test]
fn what_is_no_number_rounds_to_zero_at_six_places_and_so_does_minus_zero() {
    for n in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -0.0, -1e-9] {
        assert_eq!(round6(n).to_bits(), 0.0_f64.to_bits(), "{n}");
    }
}

#[test]
fn the_value_of_a_number_is_the_text_of_its_nine_place_rounding() {
    let text = |n: f64| Value::number9(n).text().to_owned();
    assert_eq!(text(0.1 + 0.2), "0.3");
    assert_eq!(text(1.0 / 3.0), "0.333333333");
    assert_eq!(text(2.5), "2.5");
    assert_eq!(text(1e300), "1e300");
    for n in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, -0.0] {
        assert_eq!(text(n), "0", "{n}");
    }
}
