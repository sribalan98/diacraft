use super::*;

#[test]
fn only_the_formulas_that_glue_writes_hold_an_end_on_a_line() {
    let (x, y) = (held_formula(7, "X", "0.4"), held_formula(7, "Y", "0.4"));
    assert_eq!(held_on(&x, &y), Some(7));
    for share in ["0", "1", "0.333333333333"] {
        assert_eq!(held_on(&held_formula(3, "X", share), &held_formula(3, "Y", share)), Some(3), "{share}");
    }
    for share in ["1.5", "-0.1", "nan", "inf", "0.4+0", "Width"] {
        assert_eq!(held_on(&held_formula(3, "X", share), &held_formula(3, "Y", share)), None, "{share}");
    }
    assert_eq!(held_on(&x, &held_formula(8, "Y", "0.4")), None, "another line");
    assert_eq!(held_on(&x, &held_formula(7, "Y", "0.5")), None, "another share");
    assert_eq!(held_on(&y, &x), None);
    assert_eq!(held_on("Sheet.x!BeginX", "Sheet.x!BeginY"), None);
    assert_eq!(held_on("", ""), None);
}

/// A new drawing with the commands `steps` run on it.
fn session_with(steps: &[(&str, serde_json::Value)]) -> crate::Session {
    let mut s = crate::Session::new();
    for (command, params) in std::iter::once(&("file.new", serde_json::json!({}))).chain(steps) {
        s.execute(command, params).unwrap_or_else(|e| panic!("{command} {params}: {e}"));
    }
    s
}

/// For lines: a line does not hang on itself through another, whichever end of that other holds it.
#[test]
fn a_loop_of_lines_held_by_their_second_ends_is_refused() {
    use serde_json::json;
    let mut steps = Vec::new();
    for (id, y) in [(1, 1), (2, 3), (3, 5)] {
        steps.push(("shape.draw", json!({"page": 1, "tool": "line", "points": [[1, y], [4, y]]})));
        steps.push(("sheet.add_section", json!({"id": id, "section": "User"})));
        steps.push(("sheet.add_row", json!({"id": id, "section": "User", "name": "GlueToLine"})));
        steps.push(("sheet.set_cell", json!({"id": id, "cell": "User.GlueToLine", "formula": "=TRUE"})));
    }
    // Line 2 is held at both ends: its begin on line 3, its end on line 1.
    steps.push(("connector.reconnect", json!({"id": 2, "end": "begin", "target": {"id": 3}})));
    steps.push(("connector.reconnect", json!({"id": 2, "end": "end", "target": {"id": 1}})));
    let mut s = session_with(&steps);
    let before = s.document().unwrap().clone();
    let answer = s.execute("connector.reconnect", &json!({"id": 1, "end": "end", "target": {"id": 2}}));
    assert!(answer.is_err(), "line 1 is held on line 2, whose end is held on line 1: {answer:?}");
    assert_eq!(*s.document().unwrap(), before, "nothing changed");
}
