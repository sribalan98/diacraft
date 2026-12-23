use super::super::tests::three_pieces;
use super::*;

#[test]
fn the_least_portion_of_an_open_edge_counts_both_ends_and_a_closed_edge_wraps() {
    // No point: the whole edge. One point in the middle of 10: two portions of 5.
    assert_eq!(least_portion(10.0, false, &[]), 10.0);
    assert_eq!(least_portion(10.0, false, &[5.0]), 5.0);
    // Open: the stretch from the start to the first point counts, and so does the one from the last to the end.
    assert_eq!(least_portion(10.0, false, &[1.0, 6.0]), 1.0);
    assert_eq!(least_portion(10.0, false, &[4.0, 9.5]), 0.5);
    assert_eq!(least_portion(10.0, false, &[4.0, 6.0]), 2.0);
    // Closed: one point has one gap round the whole curve, and the wrap past the start is a gap.
    assert_eq!(least_portion(10.0, true, &[3.0]), 10.0);
    assert_eq!(least_portion(10.0, true, &[1.0, 9.0]), 2.0);
    assert_eq!(least_portion(10.0, true, &[2.0, 5.0, 8.0]), 3.0);
}

#[test]
fn a_portion_never_goes_below_zero() {
    assert_eq!(least_portion(10.0, false, &[6.0, 4.0]), 0.0, "out of order places are not a negative gap");
}

#[test]
fn a_place_has_the_direction_the_edge_runs_there() {
    let edge = three_pieces();
    let mut work = OutlineWork::default();
    let place = edge.place_at(1.5, &mut work).unwrap();
    assert!((place.point.x - 1.5).abs() < 1.0e-12 && place.point.y == 0.0);
    let t = place.tangent.unwrap();
    assert!((t.x - 1.0).abs() < 1.0e-12 && t.y.abs() < 1.0e-12);
    assert_eq!(work.arc_calls, 0, "a straight piece costs no arc call");
    // A cubic's direction is its derivative's; one that stops at an end takes the direction of the control point after it.
    use diacraft_geom::kurbo::CubicBez;
    let c = PathSeg::Cubic(CubicBez::new(Point::new(0.0, 0.0), Point::new(0.0, 0.0), Point::new(0.0, 1.0), Point::new(1.0, 1.0)));
    let start = tangent_at(&c, 0.0, 1.0e-12).unwrap();
    assert!(start.x.abs() < 1.0e-12 && (start.y - 1.0).abs() < 1.0e-12, "{start:?}");
    let end = tangent_at(&c, 1.0, 1.0e-12).unwrap();
    assert!((end.x - 1.0).abs() < 1.0e-12 && end.y.abs() < 1.0e-12, "{end:?}");
}
