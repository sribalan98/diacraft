use super::*;

/// A page as wide as any: no wall but the breaks.
const WIDE: (f64, f64) = (-1.0e9, 1.0e9);

#[test]
fn an_interval_across_a_break_goes_to_the_nearer_side() {
    // Breaks at 10 and 20; a shape from 9 to 12 is across the first: left puts its right edge at 10 - 0.5 (a move of -2.5), right puts its left edge at 10.5 (1.5).
    assert_eq!(off_breaks(9.0, 12.0, &[10.0, 20.0], WIDE, 0.5), Some(1.5));
    assert_eq!(off_breaks(8.0, 10.25, &[10.0, 20.0], WIDE, 0.5), Some(-0.75));
}

#[test]
fn an_interval_that_only_touches_a_break_or_is_between_breaks_stays() {
    assert_eq!(off_breaks(8.0, 10.0, &[10.0], WIDE, 0.5), Some(0.0), "touching is not across");
    assert_eq!(off_breaks(10.0, 12.0, &[10.0], WIDE, 0.5), Some(0.0));
    assert_eq!(off_breaks(11.0, 15.0, &[10.0, 20.0], WIDE, 0.5), Some(0.0));
    assert_eq!(off_breaks(1.0, 5.0, &[], WIDE, 0.5), Some(0.0), "a page with no breaks has nothing to avoid");
}

#[test]
fn an_interval_longer_than_the_space_between_two_breaks_cannot_be_moved_off() {
    // 12 long between breaks 10 apart, on a page that reaches from 0 to 30: left of the first break is a sheet 10 wide, right of it is across the next break.
    assert_eq!(off_breaks(9.0, 21.0, &[10.0, 20.0], (0.0, 30.0), 0.5), None);
    // It would fit with no margin to spare and does not with one.
    assert_eq!(off_breaks(9.5, 19.8, &[10.0, 20.0], (0.0, 30.0), 0.5), None);
    // A shape that would go off the page's edge may not: 9 long from 8 to 17 across the break at 10 of a page from 0 to 18: right is the sheet from 10 to 18, which is 8 wide.
    assert_eq!(off_breaks(8.0, 17.0, &[10.0], (0.0, 18.0), 0.5), Some(-7.5), "left is the sheet from 0 to 10, which holds it");
}

#[test]
fn a_move_that_would_put_the_shape_across_the_next_break_goes_the_other_way() {
    // Breaks at 10, 12 and 30; the shape is [9, 13]. Right is the shorter way (1.5) and lands on [10.5, 14.5], across the break at 12; left (-3.5) lands on [5.5, 9.5].
    assert_eq!(off_breaks(9.0, 13.0, &[10.0, 12.0, 30.0], WIDE, 0.5), Some(-3.5));
}

#[test]
fn a_width_that_reads_whether_page_breaks_are_avoided_follows_a_change_of_it() {
    // What a command works out again is what it changed and what reads it.
    let mut s = crate::Session::new();
    s.execute("file.new", &serde_json::json!({"units": "us"})).unwrap();
    s.execute("shape.draw", &serde_json::json!({"page": 1, "tool": "rectangle", "points": [[1.0, 1.0], [2.0, 2.0]]})).unwrap();
    s.execute("sheet.set_cell", &serde_json::json!({"page": 1, "id": 1, "cell": "Width", "formula": "ThePage!AvoidPageBreaks+1"})).unwrap();
    let width =
        |s: &mut crate::Session| s.execute("sheet.cell", &serde_json::json!({"page": 1, "id": 1, "cell": "Width"})).unwrap()["value"].as_f64();
    assert_eq!(width(&mut s), Some(1.0));
    s.execute("page.avoid_page_breaks", &serde_json::json!({"page": 1, "on": true})).unwrap();
    assert_eq!(width(&mut s), Some(2.0), "the width reads the page as the command left it");
}
