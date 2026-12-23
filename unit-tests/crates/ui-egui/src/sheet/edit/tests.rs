use diacraft_engine::Session;

use super::*;

#[test]
fn a_fault_is_marked_from_its_byte_to_the_end_of_its_token_and_the_last_character_when_the_text_ended_early() {
    assert_eq!(fault_span("1/", 2), (1, 2), "the text ended early: the last character");
    assert_eq!(fault_span("1+*2", 2), (2, 3), "a symbol is one character");
    assert_eq!(fault_span("Width*foo.bar+1", 6), (6, 13), "a name runs to its end: letters, digits, `_` and `.`");
    assert_eq!(fault_span("1+abc", 2), (2, 5));
    assert_eq!(fault_span("", 0), (0, 0));
    assert_eq!(fault_span("é+", 3), (2, 3), "the last character, whole: the byte before it is no boundary");
    assert_eq!(fault_span("é+", 1), (0, 2), "an offset inside a character is taken back to its start");
    assert_eq!(fault_span("ab", 99), (1, 2), "an offset past the end is the end");
}

#[test]
fn a_fault_stays_inside_the_text_on_boundaries_and_is_never_empty_for_a_text_that_is_not() {
    for text in ["", "a", "é", "1/", "Width*2", "日本語+", "a.b_c d", "😀+😀"] {
        for offset in 0..text.len() + 3 {
            let (a, b) = fault_span(text, offset);
            assert!(a <= b && b <= text.len(), "{text:?} at {offset}: {a} {b}");
            assert!(text.is_char_boundary(a) && text.is_char_boundary(b), "{text:?} at {offset}: {a} {b}");
            assert!(text.is_empty() || a < b, "{text:?} at {offset}: {a} {b}");
        }
    }
}

#[test]
fn a_cell_that_reads_no_formula_is_edited_from_an_empty_text() {
    assert_eq!(edit_text_of("No Formula"), "");
    assert_eq!(edit_text_of("Width*2"), "Width*2");
    assert_eq!(edit_text_of(""), "");
}

#[test]
fn the_footers_words_say_what_a_commit_did() {
    let answer = json!({"cell": "Width", "changed": true, "recalculated": {"cells": 3, "listed": [], "more": false}, "worked_out": true});
    assert_eq!(commit_words(&answer, 2, &[]), "Worked out again: 3 cells changed, 2 on this sheet.");
    let one = json!({"cell": "Width", "changed": true, "recalculated": {"cells": 1, "listed": [], "more": false}});
    assert_eq!(commit_words(&one, 1, &[]), "Worked out again: 1 cell changed, 1 on this sheet.");
    let none = json!({"cell": "Height", "changed": true, "recalculated": {"cells": 0, "listed": [], "more": false}});
    assert_eq!(commit_words(&none, 0, &[]), "Height changed. No other cell was worked out again.");
    let same = json!({"cell": "Height", "changed": false});
    assert_eq!(commit_words(&same, 0, &[]), "Nothing changed: Height already holds this text.");
    let error = commit_words(&answer, 2, &["Width now reads #DIV/0!".to_owned()]);
    assert!(error.starts_with("Width now reads #DIV/0!. Worked out again"), "{error}");
    let more = json!({"cell": "Width", "changed": true, "recalculated": {"cells": 300, "listed": [], "more": true}});
    assert!(commit_words(&more, 256, &[]).contains("(not all are listed)"));
    let unknown = json!({"cell": "Width", "changed": true, "worked_out": false});
    assert!(commit_words(&unknown, 0, &[]).contains("cannot work this function out yet"));
}

#[test]
fn a_refusal_is_said_without_the_commands_name() {
    let bad = EngineError::BadParams { cmd: "sheet.set_cell".to_owned(), msg: "the cell Width is guarded".to_owned() };
    assert_eq!(refusal_words(&bad), "the cell Width is guarded");
    let failed = EngineError::Failed { cmd: "x".to_owned(), msg: "no document open".to_owned() };
    assert_eq!(refusal_words(&failed), "no document open");
}

#[test]
fn a_refusal_past_the_steps_is_said_as_any_other_refusal_is() {
    let past = EngineError::PastSteps { cmd: "sheet.set_cell".to_owned(), msg: "the page is too large to recalculate".to_owned() };
    assert_eq!(refusal_words(&past), "the page is too large to recalculate");
}

#[test]
fn a_change_of_the_text_takes_the_fault_and_the_refusal_away() {
    let mut edit = EditState::new(Sel::Header { section: "A".to_owned() }, "Width".to_owned(), "length".to_owned(), "1/".to_owned(), true);
    edit.dirty = false;
    edit.fault = Some(Fault { start: 1, end: 2, words: "x".to_owned() });
    edit.refusal = Some("words".to_owned());
    edit.set_text("1/".to_owned());
    assert!(edit.fault.is_some() && edit.refusal.is_some() && !edit.dirty, "the same text is no change");
    edit.set_text("1/2".to_owned());
    assert!(edit.fault.is_none() && edit.refusal.is_none() && edit.dirty);
}

/// A frame in which nothing changed asks no value again, makes no command and leaves the edit as it was.
#[test]
fn a_frame_in_which_nothing_changed_makes_no_command_and_leaves_the_edit_as_it_was() {
    let mut app = DiacraftApp::new(Session::new(), None);
    for (id, params) in [
        ("file.new", json!({})),
        ("shape.drop", json!({"master": "rectangle", "page": 1, "x": 2.0, "y": 2.0})),
        ("window.shapesheet", json!({"of": "shape", "id": 1})),
    ] {
        app.execute(id, &params).unwrap_or_else(|e| panic!("{id}: {e}"));
    }
    app.sheet_prepare();
    app.execute("window.sheetSelect", &json!({"cell": "Width"})).unwrap();
    app.execute("window.sheetEdit", &json!({"text": "1 in"})).unwrap();
    app.sheet_prepare();
    let (revision, evaluations) = (app.session.revision(), app.ui.sheet.work.evaluations);
    assert!(evaluations > 0, "the value of the typed text was asked for");
    let edit = format!("{:?}", app.ui.sheet.tabs[0].edit);
    app.sheet_prepare();
    app.sheet_prepare();
    assert_eq!((app.session.revision(), app.ui.sheet.work.evaluations), (revision, evaluations));
    assert_eq!(format!("{:?}", app.ui.sheet.tabs[0].edit), edit);
}
