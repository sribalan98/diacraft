use diacraft_engine::Session;
use serde_json::{Value, json};

use super::*;

/// The notice a batch of `steps` with the answers `results` leaves.
fn notice_of(steps: Value, results: Value) -> Option<String> {
    let mut app = DiacraftApp::new(Session::new(), None);
    app.notes_of("command.batch", &json!({"commands": steps}), &json!({"results": results}));
    app.notice().map(str::to_owned)
}

fn step(command: &str) -> Value {
    json!({"command": command})
}

#[test]
fn a_warning_of_an_odg_drawing_from_a_step_of_a_batch_is_the_notice() {
    let said = notice_of(
        json!([step("shape.drop"), step("shape.move")]),
        json!([{"warnings": ["A connector of this kind is not written to an .odg file."]}, {}]),
    );
    assert_eq!(said.as_deref(), Some("A connector of this kind is not written to an .odg file."));
}

#[test]
fn a_step_of_a_batch_in_a_batch_is_read_like_any_other() {
    let inner = json!({"commands": [step("shape.drop")]});
    let said =
        notice_of(json!([{"command": "command.batch", "params": inner}]), json!([{"results": [{"warnings": ["Not written to an .odg file."]}]}]));
    assert_eq!(said.as_deref(), Some("Not written to an .odg file."));
}

#[test]
fn the_first_words_of_a_batch_are_shown_with_how_many_more_there_were() {
    let locked = json!({"locked": [1], "says": "A lock kept a shape where it was."});
    let said = notice_of(
        json!([step("shape.move_by"), step("shape.drop"), step("shape.move_by")]),
        json!([locked, {"warnings": ["Not written to an .odg file."]}, {}]),
    );
    assert_eq!(said.as_deref(), Some("A lock kept a shape where it was. (and 1 more)"));
}

#[test]
fn long_words_of_a_batch_are_cut_and_the_count_stays() {
    let long = "x".repeat(2000);
    let locked = json!({"locked": [1], "says": long});
    let said = notice_of(json!([step("shape.move_by"), step("shape.move_by")]), json!([locked.clone(), locked])).unwrap();
    assert!(said.ends_with("\u{2026} (and 1 more)"), "{said}");
}

#[test]
fn a_batch_whose_steps_say_nothing_leaves_no_notice() {
    assert_eq!(notice_of(json!([step("shape.move_by")]), json!([{}])), None);
    // Answers that do not fit the steps are passed over.
    assert_eq!(notice_of(json!(null), json!([{"says": "x"}])), None);
    assert_eq!(notice_of(json!([{"params": {}}]), json!([{}])), None);
}
