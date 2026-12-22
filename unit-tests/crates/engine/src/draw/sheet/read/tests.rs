use super::*;

#[test]
fn a_scale_cell_that_is_no_positive_number_counts_as_one_on_its_own() {
    // Drawing over paper, each cell that is no positive number read as 1 by itself.
    assert_eq!(scale_ratio(1.0, 50.0), 50.0);
    assert_eq!(scale_ratio(4.0, 1.0), 0.25);
    for bad in [0.0, -0.0, -2.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(scale_ratio(bad, 50.0), 50.0, "paper {bad}");
        assert_eq!(scale_ratio(4.0, bad), 0.25, "drawing {bad}");
        assert_eq!(scale_ratio(bad, bad), 1.0, "both {bad}");
    }
    // A ratio past the largest number, or below the smallest, is 1.
    assert_eq!(scale_ratio(f64::MIN_POSITIVE, f64::MAX), 1.0);
    assert_eq!(scale_ratio(f64::MAX, f64::MIN_POSITIVE), 1.0);
}
