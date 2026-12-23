use super::ends_degrees_literal;

fn ends_at_last_mark(source: &str) -> bool {
    let at = source.len().checked_sub(1).expect("a quote");
    ends_degrees_literal(source.as_bytes(), at)
}

#[test]
fn the_minute_and_seconds_marks_of_a_degrees_literal_are_told_from_other_quotes() {
    for source in ["10°15'", "10.25°15'", "10°15'30\"", "10°30\"", "10°15.5'", "10°15'30.5\"", "10 °15'"] {
        assert!(ends_at_last_mark(source), "{source}");
    }
    let source = "10°15'30\"";
    let minute = source.find('\'').expect("the minute mark");
    assert!(ends_degrees_literal(source.as_bytes(), minute), "the minute mark of {source}");
    for source in ["10°x'", "'Sheet name'", "10'", "\"text\"", "10\"", "10°15'x\"", "10°x15\""] {
        assert!(!ends_at_last_mark(source), "{source}");
    }
}

#[test]
fn a_word_operator_joins_no_degrees_literal_behind_it() {
    for source in ["x _GT_10°15'", "5_gt_10°15'", "Angle _NE_10 °15'", "1 _LT_10°30\""] {
        assert!(ends_at_last_mark(source), "{source}");
    }
    for source in ["A_10°15'", "_GT10°15'", "x_Z_10°15'"] {
        assert!(!ends_at_last_mark(source), "{source}");
    }
}
