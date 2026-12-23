use super::*;
use crate::edit::geom::{resized, resized_in_proportion, visible_handles};

#[test]
fn a_corner_handle_moves_two_edges_and_an_edge_handle_one() {
    let (lo, hi) = ((1.0, 1.0), (3.0, 2.0));
    assert_eq!(resized(lo, hi, Handle::East, (4.0, 9.0), false, 0.1), ((1.0, 1.0), (4.0, 2.0)));
    assert_eq!(resized(lo, hi, Handle::NorthWest, (0.0, 3.0), false, 0.1), ((0.0, 1.0), (3.0, 3.0)));
    assert_eq!(resized(lo, hi, Handle::South, (9.0, 0.5), false, 0.1), ((1.0, 0.5), (3.0, 2.0)));
}

#[test]
fn a_resize_in_proportion_keeps_the_ratio_from_a_corner_and_grows_the_other_axis_about_its_middle_from_a_side() {
    let (lo, hi) = ((1.0, 1.0), (4.0, 3.0));
    // A corner follows the pointer's larger relative move, the opposite corner staying: 3 by 2 to 6 by 4.
    assert_eq!(resized_in_proportion(lo, hi, Handle::NorthEast, (7.0, 3.5), 0.1), ((1.0, 1.0), (7.0, 5.0)));
    // The south-west corner to (0, 0.5): 4 over 3 and 2.5 over 2, the larger share rules, so the width is 4 and the height 2 2/3, the north-east corner staying.
    let ((l, b), (r, t)) = resized_in_proportion(lo, hi, Handle::SouthWest, (0.0, 0.5), 0.1);
    assert!(l == 0.0 && r == 4.0 && t == 3.0 && (b - (3.0 - 8.0 / 3.0)).abs() < 1e-12, "{l} {b} {r} {t}");
    // The east side to x = 7: 6 wide, so 4 high about the middle (y = 2), and the west side stays.
    assert_eq!(resized_in_proportion(lo, hi, Handle::East, (7.0, 9.0), 0.1), ((1.0, 0.0), (7.0, 4.0)));
    // The north side up to y = 5: 4 high, so 6 wide about the middle (x = 2.5), and the south side stays.
    assert_eq!(resized_in_proportion(lo, hi, Handle::North, (9.0, 5.0), 0.1), ((-0.5, 1.0), (5.5, 5.0)));
    // The west side taken to the right of the east: it stops at the least width, the other axis is at least that too, about its middle.
    let ((l, b), (r, t)) = resized_in_proportion(lo, hi, Handle::West, (9.0, 0.0), 0.1);
    assert!(
        (r - 4.0).abs() < 1e-12 && (r - l - 0.1).abs() < 1e-12 && (t - b - 0.1).abs() < 1e-12 && ((b + t) / 2.0 - 2.0).abs() < 1e-12,
        "{l} {b} {r} {t}"
    );
}

#[test]
fn a_small_box_shows_its_corners_only() {
    let (lo, hi) = ((0.0, 0.0), (0.3, 0.2));
    assert_eq!(visible_handles(lo, hi, 60.0, 7.0).len(), 4, "18 by 12 points: corners only");
    assert_eq!(visible_handles(lo, (1.5, 1.0), 60.0, 7.0).len(), 8);
    // Wide and short: the north and south middles, not the east and west.
    let wide = visible_handles(lo, (2.0, 0.2), 60.0, 7.0);
    assert!(wide.contains(&Handle::North) && !wide.contains(&Handle::East));
}

#[test]
fn a_box_does_not_turn_inside_out() {
    let (lo, hi) = ((1.0, 1.0), (3.0, 2.0));
    let (nlo, nhi) = resized(lo, hi, Handle::East, (0.0, 1.5), false, 0.25);
    assert_eq!((nlo, nhi), ((1.0, 1.0), (1.25, 2.0)), "it stops at the least size past the opposite edge");
    let (nlo, nhi) = resized(lo, hi, Handle::SouthWest, (5.0, 5.0), false, 0.25);
    assert!(nlo.0 <= nhi.0 - 0.25 + 1e-12 && nlo.1 <= nhi.1 - 0.25 + 1e-12, "{nlo:?} {nhi:?}");
}

#[test]
fn shift_on_a_corner_keeps_the_proportions() {
    let (lo, hi) = ((0.0, 0.0), (2.0, 1.0));
    let (nlo, nhi) = resized(lo, hi, Handle::NorthEast, (4.0, 1.2), true, 0.1);
    let (w, h) = (nhi.0 - nlo.0, nhi.1 - nlo.1);
    assert!((w / h - 2.0).abs() < 1e-9, "{w} by {h}");
    assert_eq!(nlo, (0.0, 0.0), "the opposite corner stays");
    assert!((w - 4.0).abs() < 1e-9, "the larger relative move rules: {w}");
    // An edge handle ignores it.
    assert_eq!(resized(lo, hi, Handle::East, (4.0, 7.0), true, 0.1), ((0.0, 0.0), (4.0, 1.0)));
}
