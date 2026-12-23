use super::*;

/// The export answers a frame that met a bug with an internal error, and no `skipped` list comes with it: a sweep counts that as a failure of the case, and a page
/// the export may refuse to draw as a refusal.
#[test]
fn an_export_that_met_a_bug_while_drawing_is_a_failure_of_the_case_and_not_a_refusal() {
    let cmd = "file.export".to_owned();
    let too_large = "too large to export: the picture would have more pixels than an export makes".to_owned();
    let refused = judge("file.export", &EngineError::Failed { cmd: cmd.clone(), msg: too_large });
    assert!(refused.is_ok(), "a page too large to draw is a refusal: {refused:?}");
    let bug = judge("file.export", &EngineError::Internal { cmd, msg: "drawing the page failed: a frame that met a bug".to_owned() });
    assert!(bug.is_err(), "a bug in drawing passes for a refusal in words: {bug:?}");
}

#[test]
fn a_drawn_page_that_left_out_a_shape_to_a_bug_is_a_failure_of_the_case() {
    let left_out = |kind: &str| json!({ "bytes": 10, "skipped": [{ "kind": "Guide", "count": 1, "first": "" }, { "kind": kind, "count": 1, "first": "shape 4" }] });
    for kind in ["Recovered", "ShapeFailed"] {
        let bug = bug_left_out(&left_out(kind)).unwrap_or_else(|| panic!("{kind} passes for a picture that is whole"));
        assert!(bug.ends_with(": shape 4"), "{bug}");
    }
    assert_eq!(bug_left_out(&left_out("TextBudget")), None, "a bound that leaves out a part is no bug");
    assert_eq!(bug_left_out(&json!({ "bytes": 10 })), None);
}
