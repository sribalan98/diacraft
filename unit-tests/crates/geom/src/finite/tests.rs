use super::*;

#[test]
fn a_finite_number_is_kept_and_one_that_is_not_is_zero() {
    for v in [0.0, -0.0, 1.5, -1.0e300, f64::MIN_POSITIVE, f64::MAX, f64::MIN] {
        assert_eq!(finite_or_zero(v).to_bits(), v.to_bits(), "{v}");
    }
    for v in [f64::NAN, -f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(finite_or_zero(v).to_bits(), 0.0_f64.to_bits(), "{v}");
    }
}
