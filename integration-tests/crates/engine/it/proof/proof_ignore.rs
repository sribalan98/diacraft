//! Ignore: the check passes over one place of the open drawing for as long as it is open, saves nothing and
//! makes no undo step.

use diacraft_engine::Session;
use diacraft_engine::proof::{DictionaryLoad, LIVE_CHECK_BYTES};
use serde_json::{Value, json};

use crate::proof::proof_common::*;
use crate::run;
use crate::support::native_common::Dir;

fn ignore(s: &mut Session, id: u32, start: usize, end: usize, word: &str) -> Value {
    run(s, "spelling.ignore", json!({ "id": id, "start": start, "end": end, "word": word }))
}

fn undo_steps(s: &Session) -> usize {
    s.history().map_or(0, |history| history.undo_len())
}

/// The words an open editor on shape `id` would mark, with their characters.
fn marked(s: &mut Session, id: u32) -> Vec<(String, usize, usize)> {
    let doc = s.document().unwrap().clone();
    let check = s.check_editor_text(&doc, 1, id, LIVE_CHECK_BYTES, DictionaryLoad::Now);
    check.findings.into_iter().map(|f| (f.word, f.start, f.end)).collect()
}

#[test]
fn ignore_passes_one_place_and_the_walk_stops_at_the_others() {
    english();
    let (mut s, _dir) = drawing(&texts(&["teh cat", "a teh dog"]));
    assert_eq!(words(&walk(&mut s, Value::Null)), ["teh", "teh"]);
    let steps = undo_steps(&s);
    let done = ignore(&mut s, 1, 0, 3, "teh");
    assert_eq!((done["changed"].as_bool(), done["nth"].as_u64()), (Some(true), Some(0)), "{done}");
    assert_eq!(walk(&mut s, Value::Null), [(1, 2, "teh".to_owned())], "only the other copy is left");
    let listed = run(&mut s, "spelling.check", json!({}));
    assert_eq!(listed["findings"].as_array().map(Vec::len), Some(1), "{listed}");
    assert_eq!(undo_steps(&s), steps, "no undo step");
    assert_eq!((text_of(&s, 1, 1).as_str(), text_of(&s, 1, 2).as_str()), ("teh cat", "a teh dog"), "no text changed");
    assert_eq!(run(&mut s, "spelling.ignored", json!({}))["places"], 1);
    assert_eq!(ignore(&mut s, 1, 0, 3, "teh")["changed"], false, "a place passed is not passed twice");
}

#[test]
fn ignore_all_still_passes_every_copy() {
    english();
    let (mut s, _dir) = drawing(&texts(&["teh cat", "a teh dog"]));
    ignore(&mut s, 1, 0, 3, "teh");
    run(&mut s, "spelling.ignore_all", json!({ "word": "teh" }));
    assert!(walk(&mut s, Value::Null).is_empty());
}

#[test]
fn a_place_is_the_word_with_the_text_just_round_it() {
    english();
    let pad = "the cat dog a this is and one two ";
    let text = format!("{pad}{pad}teh {pad}{pad}");
    let (mut s, _dir) = drawing(&texts(&[&text]));
    let at = pad.len() * 2;
    ignore(&mut s, 1, at, at + 3, "teh");
    assert!(walk(&mut s, Value::Null).is_empty());
    // A change far from the word leaves it passed over.
    run(&mut s, "shape.set_text", json!({ "id": 1, "text": "a ", "start": 0, "end": 0 }));
    assert!(walk(&mut s, Value::Null).is_empty(), "far away");
    // A change beside it makes it a finding again.
    run(&mut s, "shape.set_text", json!({ "id": 1, "text": " ", "start": at + 2 + 4, "end": at + 2 + 4 }));
    assert_eq!(words(&walk(&mut s, Value::Null)), ["teh"], "next to it");
}

#[test]
fn another_word_at_the_place_is_a_finding() {
    english();
    let (mut s, _dir) = drawing(&texts(&["teh cat"]));
    ignore(&mut s, 1, 0, 3, "teh");
    run(&mut s, "shape.set_text", json!({ "id": 1, "text": "tha", "start": 0, "end": 3 }));
    assert_eq!(words(&walk(&mut s, Value::Null)), ["tha"]);
}

#[test]
fn a_repeated_word_and_a_locked_shape_can_be_passed_over() {
    english();
    let (mut s, _dir) = drawing(&texts(&["the the cat", "teh"]));
    run(&mut s, "shape.protect", json!({ "ids": [2], "locks": { "text_edit": true } }));
    assert_eq!(walk(&mut s, Value::Null).len(), 2);
    ignore(&mut s, 1, 4, 7, "the");
    ignore(&mut s, 2, 0, 3, "teh");
    assert!(walk(&mut s, Value::Null).is_empty());
}

#[test]
fn ignore_names_what_it_refuses() {
    english();
    let (mut s, _dir) = drawing(&texts(&["teh cat"]));
    let params = |start: usize, end: usize, word: &str| json!({ "id": 1, "start": start, "end": end, "word": word });
    assert!(refused(&mut s, "spelling.ignore", params(4, 7, "cat")).contains("no misspelled or repeated word `cat`"));
    assert!(refused(&mut s, "spelling.ignore", params(0, 3, "tha")).contains("no misspelled or repeated word"));
    assert!(refused(&mut s, "spelling.ignore", params(0, 99, "teh")).contains("no misspelled or repeated word"));
    assert!(refused(&mut s, "spelling.ignore", json!({ "id": 9, "start": 0, "end": 3, "word": "teh" })).contains("no shape 9"));
    assert!(refused(&mut s, "spelling.ignore", json!({ "id": 1, "word": "teh" })).contains("`start` and `end` are needed"));
    run(&mut s, "text.format", json!({ "ids": [1], "no_proofing": true }));
    assert!(refused(&mut s, "spelling.ignore", params(0, 3, "teh")).contains("is not checked"));
    assert_eq!(run(&mut s, "spelling.ignored", json!({}))["places"], 0, "nothing was passed over");
}

#[test]
fn another_drawing_forgets_the_places() {
    english();
    let builder = diacraft_testkit::package::VsdxBuilder::new().page(page(1, &texts(&["teh cat"])));
    let dir = Dir::new();
    let path = dir.write("a.vsdx", &builder.build());
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({ "path": path }));
    ignore(&mut s, 1, 0, 3, "teh");
    assert!(walk(&mut s, Value::Null).is_empty());
    run(&mut s, "file.open", json!({ "path": path }));
    assert_eq!(words(&walk(&mut s, Value::Null)), ["teh"], "a drawing opened again starts with none passed");
    assert_eq!(run(&mut s, "spelling.ignored", json!({}))["places"], 0);
}

#[test]
fn an_open_editor_does_not_mark_a_place_that_was_passed_over() {
    english();
    let (mut s, _dir) = drawing(&texts(&["teh cat teh", "teh"]));
    assert_eq!(marked(&mut s, 1), [("teh".to_owned(), 0, 3), ("teh".to_owned(), 8, 11)]);
    let doc = s.document().unwrap().clone();
    assert_eq!(s.pass_over_in_editor_text(&doc, 1, 1, 0, 3, "teh"), Ok(true));
    assert_eq!(marked(&mut s, 1), [("teh".to_owned(), 8, 11)], "the other copy in the shape is marked still");
    assert_eq!(marked(&mut s, 2), [("teh".to_owned(), 0, 3)], "and another shape's");
    assert_eq!(undo_steps(&s), 0);
}

#[test]
fn the_walk_says_which_shape_of_its_id_a_finding_is_in() {
    english();
    let (mut s, _dir) = drawing(&texts(&["teh"]));
    let answer = run(&mut s, "spelling.next", json!({}));
    assert_eq!(answer["found"]["nth"], 0, "{answer}");
}

#[test]
fn an_editor_passes_over_only_a_word_the_check_finds() {
    english();
    let (mut s, _dir) = drawing(&texts(&["teh cat"]));
    let doc = s.document().unwrap().clone();
    let why = s.pass_over_in_editor_text(&doc, 1, 1, 4, 7, "cat").unwrap_err();
    assert!(why.contains("no misspelled or repeated word `cat`"), "{why}");
    let why = s.pass_over_in_editor_text(&doc, 1, 9, 0, 3, "teh").unwrap_err();
    assert!(why.contains("no shape 9"), "{why}");
    assert_eq!(run(&mut s, "spelling.ignored", json!({}))["places"], 0);
}

/// A place is of the document it is in. A master window holds a page 1 and a shape 1 of its own, and a word passed over there is still a finding in the drawing's shape 1, whose text is the same.
#[test]
fn a_word_ignored_in_a_master_window_is_still_a_finding_in_the_drawing() {
    english();
    let (mut s, _dir) = drawing(&texts(&["teh cat"]));
    let master = s.document().unwrap().clone();
    let window = diacraft_engine::test_support::add_side_master(&mut s, "drawing", 7, "Master 7", master).unwrap();
    run(&mut s, "document.activate", json!({ "document": window }));
    ignore(&mut s, 1, 0, 3, "teh");
    assert!(walk(&mut s, Value::Null).is_empty(), "passed over in the master window");
    run(&mut s, "document.activate", json!({ "document": "drawing" }));
    assert_eq!(words(&walk(&mut s, Value::Null)), ["teh"], "and not in the drawing");
}

/// The places of a master's window are the master's: a window of it opened again in the session, which has a number of its own, has them.
#[test]
fn a_word_ignored_in_a_master_window_stays_ignored_when_the_window_is_opened_again() {
    english();
    let (mut s, _dir) = drawing(&texts(&["teh cat"]));
    let master = s.document().unwrap().clone();
    let open = |s: &mut Session| {
        let window = diacraft_engine::test_support::add_side_master(s, "drawing", 7, "Master 7", master.clone()).unwrap();
        run(s, "document.activate", json!({ "document": window }));
        window
    };
    let window = open(&mut s);
    ignore(&mut s, 1, 0, 3, "teh");
    run(&mut s, "master.close", json!({ "update": false, "document": window }));
    assert_ne!(open(&mut s), window);
    assert!(walk(&mut s, Value::Null).is_empty(), "passed over in the window opened again");
}
