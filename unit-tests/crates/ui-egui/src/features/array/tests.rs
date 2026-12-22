use super::*;

fn dialog(unit: Unit, k: f64, spacing: &str) -> ArrayDialog {
    let draft = Draft {
        rows: " 3 ".to_owned(),
        columns: "2".to_owned(),
        row_spacing: spacing.to_owned(),
        column_spacing: "1".to_owned(),
        edges: false,
        match_rotation: true,
    };
    ArrayDialog { page: 1, unit, k, draft, applied: None, error: None }
}

#[test]
fn what_apply_made_is_what_the_fields_still_hold() {
    let mut d = dialog(Unit::Inch, 1.0, "1");
    assert!(!d.made(), "nothing was applied");
    d.applied = Some(d.draft.clone());
    assert!(d.made());
    d.draft.edges = true;
    assert!(!d.made(), "the other choice of spacing is a change");
}

#[test]
fn the_lengths_are_the_drawings_and_the_command_takes_paper_inches() {
    // A plan where 12 drawing inches are one paper inch.
    let p = dialog(Unit::Inch, 12.0, "6").params(&[4]).unwrap();
    assert_eq!(
        p,
        json!({"ids": [4], "rows": 3, "row_spacing": 0.5, "columns": 2, "column_spacing": 1.0 / 12.0, "between": "centers", "match_rotation": true, "page": 1})
    );
    // A number with no unit is in the page's unit.
    let p = dialog(Unit::Millimetre, 1.0, "-25.4").params(&[1, 2]).unwrap();
    // 25.4 mm is an inch, to the last digit a conversion keeps.
    assert!((p["row_spacing"].as_f64().unwrap() + 1.0).abs() < 1.0e-9, "{p}");
}

#[test]
fn a_field_that_is_no_number_is_refused_in_words_that_name_it() {
    let mut d = dialog(Unit::Inch, 1.0, "abc");
    assert!(d.params(&[1]).unwrap_err().starts_with("Rows, Spacing: "));
    d.draft.row_spacing = "1".to_owned();
    d.draft.columns = "2.5".to_owned();
    assert!(d.params(&[1]).unwrap_err().starts_with("Columns, Number: "));
    d.draft.columns = "-1".to_owned();
    assert!(d.params(&[1]).is_err());
}
