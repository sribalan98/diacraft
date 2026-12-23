use super::*;

fn draft(polar: bool, a: &str, b: &str) -> Draft {
    Draft { polar, x: a.to_owned(), y: b.to_owned(), distance: a.to_owned(), angle: b.to_owned(), duplicate: false }
}

fn dialog(unit: Unit, k: f64, draft: Draft) -> MoveDialog {
    MoveDialog { unit, k, draft, applied: None, error: None }
}

#[test]
fn the_lengths_are_the_drawings_and_the_command_takes_paper_inches() {
    let p = dialog(Unit::Inch, 4.0, draft(false, "2", "-1")).params(&[3], 1).unwrap();
    assert_eq!(p, json!({"ids": [3], "page": 1, "duplicate": false, "dx": 0.5, "dy": -0.25}));
    let p = dialog(Unit::Millimetre, 1.0, draft(true, "25.4", "90 deg")).params(&[3], 2).unwrap();
    // 25.4 mm is an inch, to the last digit a conversion keeps.
    assert!((p["distance"].as_f64().unwrap() - 1.0).abs() < 1.0e-9, "{p}");
    assert_eq!((&p["ids"], &p["page"], &p["duplicate"], &p["angle"]), (&json!([3]), &json!(2), &json!(false), &json!(90.0)));
}

#[test]
fn a_field_that_is_no_number_is_refused_in_words_that_name_it() {
    for (polar, a, b, field) in
        [(false, "x", "0", "Horizontal"), (false, "0", "x", "Vertical"), (true, "x", "0", "Distance"), (true, "0", "x", "Angle")]
    {
        let words = dialog(Unit::Inch, 1.0, draft(polar, a, b)).params(&[1], 1).unwrap_err();
        assert!(words.starts_with(&format!("{field}: ")), "{words}");
    }
}

#[test]
fn what_apply_made_is_what_the_fields_still_hold() {
    let mut d = dialog(Unit::Inch, 1.0, draft(false, "1", "0"));
    assert!(!d.made(), "nothing was applied");
    d.applied = Some(d.draft.clone());
    assert!(d.made());
    d.draft.duplicate = true;
    assert!(!d.made(), "a box ticked is a change");
}
