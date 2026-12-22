use super::*;

#[test]
fn tiles_run_from_the_one_that_holds_the_least_to_the_one_that_holds_the_most() {
    assert_eq!(tiles(-50.0, 220.0, 850.0), Some((-1, 0)), "the vector V2 across: from -1 to 1 less one");
    assert_eq!(tiles(200.0, 1250.0, 1100.0), Some((0, 1)));
    assert_eq!(tiles(0.0, 850.0, 850.0), Some((0, 0)), "a drawing that ends on a tile's edge is on that tile");
    assert_eq!(tiles(0.0, 850.5, 850.0), Some((0, 1)));
    assert_eq!(tiles(850.0, 900.0, 850.0), Some((1, 1)));
    assert_eq!(tiles(5.0, 5.0, 850.0), Some((0, 0)), "a point is one tile");
    assert_eq!(tiles(0.0, 0.0, 850.0), Some((0, 0)));
    assert_eq!(tiles(900.0, 10.0, 850.0), Some((1, 1)), "the wrong way round is one tile, and never fewer");
}

#[test]
fn tiles_are_none_for_a_tile_of_no_size_and_for_anything_that_is_no_number() {
    for tile in [0.0, -1.0, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(tiles(0.0, 1.0, tile), None, "{tile}");
    }
    assert_eq!(tiles(f64::NAN, 1.0, 850.0), None);
    assert_eq!(tiles(0.0, f64::INFINITY, 850.0), None);
    // Past what a tile number holds, none; at the page's own limits, a number.
    assert_eq!(tiles(0.0, 1e300, 1.0), None);
    assert!(tiles(-1e7, 1e7, 0.001).is_some(), "a tile of a thousandth of a px at the coordinate cap");
    let (first, last) = tiles(-1e7, 1e7, 0.001).unwrap_or((0, 0));
    assert!(first < 0 && last > 0 && first.checked_mul(2).is_some());
}
