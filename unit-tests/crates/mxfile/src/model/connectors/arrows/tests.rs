use super::*;

#[test]
fn the_nearest_base_is_the_class_of_any_number() {
    assert_eq!([0.02, 0.0225, 0.024, 0.03, 0.055, 0.0901, 9.0, -1.0].map(nearest_end_size), [0, 0, 1, 1, 4, 5, 5, 0]);
    assert_eq!([f64::NAN, f64::INFINITY, f64::NEG_INFINITY].map(nearest_end_size), [0, 0, 0]);
}

#[test]
fn every_name_of_the_table_is_its_mark_and_the_rest_is_none() {
    assert_eq!(Mark::of(Some("classicThin")), Mark::Classic);
    assert_eq!(Mark::of(Some("ERzeroToMany")), Mark::ErZeroToMany);
    assert_eq!(Mark::of(Some("openAsync")), Mark::Other);
    for none in [None, Some("none"), Some("banana"), Some(""), Some("Classic")] {
        assert_eq!(Mark::of(none), Mark::None, "{none:?}");
    }
}

#[test]
fn a_filled_mark_and_a_hollow_one_have_the_codes_of_the_table() {
    assert_eq!([Mark::Classic.code(true), Mark::Classic.code(false)], [5, 17]);
    assert_eq!([Mark::Block.code(true), Mark::Block.code(false)], [4, 16]);
    assert_eq!([Mark::DoubleBlock.code(true), Mark::DoubleBlock.code(false)], [39, 40]);
    assert_eq!([Mark::Diamond.code(true), Mark::Diamond.code(false)], [22, 22]);
    assert_eq!(Mark::None.code(true), 0);
    assert!(Mark::Diamond.approximate(true) && !Mark::Diamond.approximate(false) && Mark::Dash.approximate(false) && !Mark::Block.approximate(true));
}

#[test]
fn the_size_class_is_the_nearest_base_and_a_tie_goes_to_the_smaller() {
    assert_eq!([arrow_size(6.0, 1.0), arrow_size(12.0, 1.0), arrow_size(10.0, 2.0)], [1, 4, 2]);
    assert_eq!([arrow_size(1.0, 1.0), arrow_size(-50.0, 1.0), arrow_size(100.0, 1.0)], [0, 0, 5]);
    for (s, w) in [(f64::NAN, 1.0), (6.0, f64::NAN), (f64::INFINITY, f64::NEG_INFINITY), (f64::MAX, f64::MAX)] {
        assert!(arrow_size(s, w) <= 5);
    }
    assert_eq!(arrow_size(f64::NAN, f64::NAN), 1, "the defaults: 6 px on a line of 1 px");
}
