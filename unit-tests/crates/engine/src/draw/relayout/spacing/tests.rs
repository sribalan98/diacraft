use super::*;

#[test]
fn the_gaps_between_three_columns_are_made_equal_and_the_first_stays() {
    // Boxes 2 wide at 0..2, 3..5, 9..11 with a gap of 1 wanted: the second goes from a gap of 1 to 1 (stays), the third from 4 to 1 (goes 3 left).
    let (d, n) = alone(&[(0.0, 2.0), (3.0, 5.0), (9.0, 11.0)], 1.0);
    assert_eq!((d, n), (vec![0.0, 0.0, -3.0], 3));
}

#[test]
fn shapes_that_overlap_along_the_axis_are_one_column_and_keep_their_places_in_it() {
    // Two overlapping boxes (0..4 and 1..3) are one group of span 0..4; the one at 6..8 is put 1 after it, at 5..7: a move of -1. The first group's boxes do not move.
    let (d, n) = alone(&[(0.0, 4.0), (1.0, 3.0), (6.0, 8.0)], 1.0);
    assert_eq!((d, n), (vec![0.0, 0.0, -1.0], 2));
}

#[test]
fn boxes_that_only_touch_are_two_columns() {
    let (d, n) = alone(&[(0.0, 2.0), (2.0, 4.0)], 1.0);
    assert_eq!((d, n), (vec![0.0, 1.0], 2), "touching is not overlapping: the second is put a gap after the first");
}

#[test]
fn the_order_the_boxes_are_given_in_does_not_matter() {
    let a = alone(&[(9.0, 11.0), (0.0, 2.0), (3.0, 5.0)], 1.0);
    assert_eq!(a, (vec![-3.0, 0.0, 0.0], 3));
}

#[test]
fn one_box_and_no_box_make_no_move() {
    assert_eq!(alone(&[(3.0, 5.0)], 1.0), (vec![0.0], 1));
    assert_eq!(alone(&[], 1.0), (vec![], 0));
}

#[test]
fn boxes_too_close_are_moved_apart() {
    // 0..2 and 2.2..4.2 with a gap of 1 wanted: the second goes 0.8 right.
    let (d, _) = alone(&[(0.0, 2.0), (2.2, 4.2)], 1.0);
    assert!((d[1] - 0.8).abs() < 1e-9, "{d:?}");
}

#[test]
fn the_gaps_go_between_the_reaches_and_the_groups_are_made_of_the_spans() {
    // The case C: squares 1.5..2.5, 3..4 and 6..7, each with a graphic reaching 1.3125 past its right edge, a gap of 0.375. The first reach (to 3.8125) runs over the
    // second square, which still makes its own group; the second goes to 3.8125 + 0.375 = 4.1875 (+1.1875), and the third to 5.3125 + 1.1875 + 0.375 = 6.875 (+0.875).
    let spans = [(1.5, 2.5), (3.0, 4.0), (6.0, 7.0)];
    let reach = [(1.5, 3.8125), (3.0, 5.3125), (6.0, 8.3125)];
    let (d, n) = spread(&spans, &reach, 0.375, Close::Every);
    assert_eq!(n, 3);
    assert!(d[0].abs() < 1e-9 && (d[1] - 1.1875).abs() < 1e-9 && (d[2] - 0.875).abs() < 1e-9, "{d:?}");
    // A reach that starts before its span: the gap counts from the reach's first edge.
    let reach = [(1.0, 2.5), (2.5, 4.0), (5.5, 7.0)];
    let (d, _) = spread(&spans, &reach, 0.375, Close::Every);
    assert!(d[0].abs() < 1e-9 && (d[1] - 0.375).abs() < 1e-9 && (d[2] + 0.75).abs() < 1e-9, "{d:?}");
}

#[test]
fn a_missing_reach_is_the_span() {
    assert_eq!(spread(&[(0.0, 2.0), (3.0, 5.0), (9.0, 11.0)], &[], 1.0, Close::Every), (vec![0.0, 0.0, -3.0], 3));
}

/// [`spread`] with no graphics, every gap closing: each reach is its span.
fn alone(spans: &[(f64, f64)], gap: f64) -> (Vec<f64>, usize) {
    spread(spans, spans, gap, Close::Every)
}

fn near_all(have: &[f64], want: &[f64]) -> bool {
    have.len() == want.len() && have.iter().zip(want).all(|(a, b)| (a - b).abs() < 1e-9)
}

#[test]
fn with_nothing_selected_a_gap_up_to_four_spacings_closes_and_a_wider_one_moves_along() {
    // Unit boxes at 0..1, 1.5..2.5 and then a gap of 1.5, 1.6 or 2 after the second, at a spacing of 0.375: the second closes to 0.375 (-0.125); the third closes at 1.5 (4 x 0.375,
    // the boundary) and keeps a wider gap, moving -0.125 along with the second.
    for (third, want) in [(4.0, -1.25), (4.1, -0.125), (4.5, -0.125)] {
        let spans = [(0.0, 1.0), (1.5, 2.5), (third, third + 1.0)];
        let (d, n) = spread(&spans, &spans, 0.375, Close::UpToLine);
        assert!(n == 3 && near_all(&d, &[0.0, -0.125, want]), "third at {third}: {d:?}");
    }
    // Overlapping reaches (a graphic over the next box) grow to the spacing.
    let (d, _) = spread(&[(0.0, 1.0), (1.5, 2.5)], &[(0.0, 2.0), (1.5, 2.5)], 0.375, Close::UpToLine);
    assert!(near_all(&d, &[0.0, 0.875]), "{d:?}");
}

#[test]
fn the_line_counts_a_gap_within_the_touch_tolerance_of_it_as_on_it() {
    assert!(within_line(2.0, 0.5) && within_line(2.0 + 0.5e-9, 0.5) && within_line(-3.0, 0.5));
    assert!(!within_line(2.0 + 2.0e-9, 0.5) && !within_line(2.05, 0.5) && !within_line(f64::NAN, 0.5));
    assert!(within_line(1.5, 0.375) && !within_line(1.55, 0.375));
}

#[test]
fn a_marked_group_closes_however_wide_and_an_unmarked_one_keeps_its_gap_however_narrow() {
    // The squares: 1.5..2.5, 3..4, 6..7 and 7.5..8.5, the second and third marked. The second closes 0.5 to 0.375 (-0.125), the third closes its 2 to 0.375 (from 6 to 4.25,
    // -1.75), and the fourth, unmarked, keeps its 0.5 and goes as far as the third.
    let spans = [(1.5, 2.5), (3.0, 4.0), (6.0, 7.0), (7.5, 8.5)];
    let (d, n) = spread(&spans, &spans, 0.375, Close::Marked(&[false, true, true, false]));
    assert!(n == 4 && near_all(&d, &[0.0, -0.125, -1.75, -1.75]), "{d:?}");
    // The first group stays though it is marked, an unmarked one that is too close keeps its gap, and a group with one marked member closes.
    let spans = [(0.0, 1.0), (1.2, 2.2), (4.0, 5.0), (4.5, 5.5)];
    let (d, n) = spread(&spans, &spans, 0.5, Close::Marked(&[true, false, false, true]));
    assert!(n == 3 && near_all(&d, &[0.0, 0.0, -1.3, -1.3]), "{d:?}");
    // A missing mark is false.
    let (d, _) = spread(&spans, &spans, 0.5, Close::Marked(&[]));
    assert!(near_all(&d, &[0.0; 4]), "{d:?}");
}

#[test]
fn a_width_that_reads_the_space_between_shapes_follows_a_change_of_it() {
    // What a command works out again is what it changed and what reads it.
    let mut s = crate::Session::new();
    s.execute("file.new", &serde_json::json!({"units": "us"})).unwrap();
    s.execute("shape.draw", &serde_json::json!({"page": 1, "tool": "rectangle", "points": [[1.0, 1.0], [2.0, 2.0]]})).unwrap();
    s.execute("page.spacing", &serde_json::json!({"page": 1, "horizontal": 0.5})).unwrap();
    s.execute("sheet.set_cell", &serde_json::json!({"page": 1, "id": 1, "cell": "Width", "formula": "ThePage!AvenueSizeX + 1 in"})).unwrap();
    let width =
        |s: &mut crate::Session| s.execute("sheet.cell", &serde_json::json!({"page": 1, "id": 1, "cell": "Width"})).unwrap()["value"].as_f64();
    assert_eq!(width(&mut s), Some(1.5));
    s.execute("page.spacing", &serde_json::json!({"page": 1, "horizontal": 1.5})).unwrap();
    assert_eq!(width(&mut s), Some(2.5), "the width reads the space the command wrote");
}
