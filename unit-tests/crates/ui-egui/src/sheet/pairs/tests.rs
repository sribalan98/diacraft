use super::*;

#[test]
fn the_columns_of_pairs_are_one_to_three_by_the_width_for_any_input() {
    assert_eq!(pair_columns(100.0), 1);
    assert_eq!(pair_columns(299.9), 1);
    assert_eq!(pair_columns(600.0), 2);
    assert_eq!(pair_columns(900.0), 3);
    assert_eq!(pair_columns(5000.0), MAX_PAIR_COLUMNS);
    for odd in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY, -3.0, 0.0] {
        assert_eq!(pair_columns(odd), 1, "{odd}");
    }
}
