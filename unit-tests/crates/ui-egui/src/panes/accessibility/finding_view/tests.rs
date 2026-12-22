use serde_json::json;

use super::super::checked_of;

#[test]
fn an_answer_is_read_as_the_pane_keeps_it_and_a_malformed_one_is_read_as_empty() {
    let answer = json!({
        "findings": [
            {"rule": "alt_text_missing_on_shape", "severity": "error", "page": 3, "shape": 7, "row": null, "name": "Box", "message": "m", "fix": {"action": "add_alt_text"}},
            {"rule": "page_has_default_name", "severity": "warning", "page": 3, "shape": null, "row": null, "name": "Page-1", "message": "n", "fix": {"action": "rename_page"}},
            {"rule": "broken", "page": "not a number"},
        ],
        "errors": 1, "warnings": 1, "pages_checked": 1, "shapes_checked": 4, "cut": true, "cut_reason": "10000 findings",
        "rules": [{"id": "alt_text_missing_on_shape", "severity": "error", "title": "Missing alt text", "advice": "Add some", "count": 1}],
    });
    let checked = checked_of(&answer, 1, 2, |p| format!("page {p}"));
    assert_eq!((checked.errors, checked.warnings, checked.pages, checked.shapes), (1, 1, 1, 4));
    assert_eq!(checked.findings.len(), 2, "the finding with no page number is left out");
    assert_eq!(
        (checked.findings[0].shape, checked.findings[0].page_name.as_str(), checked.findings[0].fix.as_str()),
        (Some(7), "page 3", "add_alt_text")
    );
    assert_eq!(checked.findings[0].label(), "Box (page 3)");
    assert_eq!(checked.findings[1].label(), "Page-1");
    assert_eq!(checked.cut.as_deref(), Some("10000 findings"));
    assert_eq!(checked.rules[0].count, 1);
    let empty = checked_of(&json!({}), 0, 0, |_| String::new());
    assert!(empty.findings.is_empty() && empty.cut.is_none() && empty.rules.is_empty());
    let not_cut = checked_of(&json!({"cut": false, "cut_reason": null}), 0, 0, |_| String::new());
    assert!(not_cut.cut.is_none());
}
