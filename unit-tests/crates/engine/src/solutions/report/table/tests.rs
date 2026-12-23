use super::*;

#[test]
#[expect(clippy::cast_precision_loss, reason = "MAX_LINES is the table's line cap of 8, exact in f64")]
fn a_column_is_as_wide_as_its_longest_text_within_its_bounds() {
    let rows = vec![vec!["V1".to_owned(), "x".repeat(400)]];
    let plan = layout(&["Text", "Description"], &rows);
    assert!((plan.widths[0] - MIN_COLUMN_IN).abs() < 1e-12, "a short column is the narrowest");
    assert!((plan.widths[1] - MAX_COLUMN_IN).abs() < 1e-12, "a long one the widest");
    assert_eq!(plan.heights.len(), 2, "the heading and the row");
    assert!((plan.heights[1] - (MAX_LINES as f64 * LINE_IN + 2.0 * MARGIN_IN)).abs() < 1e-12, "a long text wraps to the most lines");
    assert!((plan.heights[0] - (LINE_IN + 2.0 * MARGIN_IN)).abs() < 1e-12, "the heading takes one line");
}

#[test]
fn a_line_holds_at_least_one_character() {
    assert_eq!(lines(0, 0.0), 1);
    assert_eq!(lines(5, f64::NAN), MAX_LINES.min(5));
    assert_eq!(lines(1, 10.0), 1);
}
