use super::*;

fn answer() -> Value {
    json!({
        "issues": [
            {"id": 1, "description": "A connector is not glued", "category": "Connectivity", "page": 1, "shape": 5, "ignored": false, "ignored_by": null, "note": null,
             "fix": {"action": "delete_connector", "command": "shape.delete", "params": {"ids": [5], "page": 1}}},
            {"id": 2, "description": "Overlapping shapes", "category": "Layout", "page": 2, "shape": 7, "ignored": true, "ignored_by": "issue", "note": "shape not found", "fix": null},
            {"description": "no id"},
        ],
        "ignored": 1, "show_ignored": true, "last_validated": "2026-12-09T09:30:00",
    })
}

#[test]
fn an_answer_is_read_as_the_pane_keeps_it_and_a_row_with_no_id_is_left_out() {
    let listed = listed_of(&answer(), 1, 2);
    assert_eq!(listed.issues.len(), 2);
    assert_eq!(listed.issues[0].fix.as_ref().map(FixView::words), Some("Delete Connector"));
    assert_eq!((listed.issues[1].ignored, listed.issues[1].ignored_by.as_str(), listed.issues[1].note.as_str()), (true, "issue", "shape not found"));
    assert!(listed.issues[1].fix.is_none());
    assert_eq!((listed.ignored, listed.show_ignored), (1, true));
    let empty = listed_of(&json!({}), 0, 0);
    assert!(empty.issues.is_empty() && empty.last_validated.is_none() && !empty.show_ignored);
}

#[test]
fn the_status_line_says_when_and_how_many() {
    let listed = listed_of(&answer(), 0, 0);
    let at = "2026-12-09T09:30:00".parse::<jiff::civil::DateTime>().unwrap();
    let (date, time) = diacraft_engine::print::system_short_date_and_time(at).unwrap();
    assert_eq!(status_line(&listed), format!("Last checked {date} {time}: 1 issue, 1 ignored"));
    let none = listed_of(&json!({"issues": []}), 0, 0);
    assert_eq!(status_line(&none), "Not checked yet: 0 issues");
}

#[test]
fn the_status_line_shows_a_stored_time_as_a_local_date_and_time() {
    // The region writes the short date's year its own way (`12/9/26` in the United States, `09/12/2026` in Britain): the words are its own for the 9th of December 2026.
    let stored = "2026-12-09T09:30:00Z";
    let listed = listed_of(&json!({"issues": [], "last_validated": stored}), 0, 0);
    let local = jiff::tz::TimeZone::system().to_datetime(stored.parse::<jiff::Timestamp>().unwrap());
    let (date, time) = diacraft_engine::print::system_short_date_and_time(local).unwrap();
    let line = status_line(&listed);
    assert_eq!(local.year(), 2026, "{line}");
    assert_eq!(line, format!("Last checked {date} {time}: 0 issues"));
    assert!(!line.contains('T'), "{line}");
    assert!(!line.contains('Z'), "{line}");
}

#[test]
fn the_status_line_shows_a_stored_text_that_is_no_time_as_it_is() {
    let listed = listed_of(&json!({"issues": [], "last_validated": "checked by hand"}), 0, 0);
    assert_eq!(status_line(&listed), "Last checked checked by hand: 0 issues");
}

#[test]
fn the_rule_column_takes_what_the_other_columns_leave() {
    // A pane 300 points wide whose categories are at most ten characters at the label font: Rule keeps well over 62% of the width.
    let (rule, category, ignored) = column_widths(300.0, 60.0, None);
    assert!(rule > 300.0 * 0.62, "Rule is {rule} of 300 points");
    assert_eq!((category, ignored), (72.0, 0.0));
    // However wide the categories, their column is at most 38% of the pane and Rule has the rest.
    let (rule, category, _) = column_widths(300.0, 1_000.0, None);
    assert!(category <= 300.0 * 0.38 + 0.001, "Category is {category}");
    assert!(rule + category <= 300.0 + 0.001);
    // The Ignored column is its heading plus 12 points, taken from Rule.
    let (rule, _, ignored) = column_widths(300.0, 60.0, Some(50.0));
    assert_eq!((rule, ignored), (166.0, 62.0));
}

#[test]
fn the_rows_are_arranged_by_the_column_asked() {
    let listed = listed_of(&answer(), 0, 0);
    let by = |how| arranged(&listed.issues, how).iter().map(|i| i.id).collect::<Vec<_>>();
    assert_eq!(by(Arrange::Rules), [1, 2]);
    assert_eq!(by(Arrange::Rule), [1, 2]);
    assert_eq!(by(Arrange::Category), [1, 2]);
    assert_eq!(by(Arrange::Page), [1, 2]);
}
