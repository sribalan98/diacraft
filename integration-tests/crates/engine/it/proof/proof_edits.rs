//! Change, Change All, Delete, Delete All, Ignore All and Add.

use diacraft_engine::Session;
use diacraft_testkit::package::{MasterSpec, VsdxBuilder, shape_with};
use serde_json::{Value, json};

use crate::proof::proof_common::*;
use crate::run;

#[test]
fn change_all_corrects_every_shape_in_one_step() {
    english();
    let (mut s, _dir) = drawing(&texts(&["teh cat", "a teh dog"]));
    let done = run(&mut s, "spelling.change_all", json!({ "word": "teh", "to": "the" }));
    assert_eq!((done["occurrences"].as_u64(), done["shapes"].as_u64(), done["locked"].as_u64()), (Some(2), Some(2), Some(0)), "V2");
    assert_eq!(done.get("says"), None);
    assert_eq!((text_of(&s, 1, 1).as_str(), text_of(&s, 1, 2).as_str()), ("the cat", "a the dog"));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!((text_of(&s, 1, 1).as_str(), text_of(&s, 1, 2).as_str()), ("teh cat", "a teh dog"));
    assert!(walk(&mut s, Value::Null).len() == 2);
}

#[test]
fn change_all_takes_the_case_of_what_it_replaces() {
    english();
    let (mut s, _dir) = drawing(&texts(&["Teh", "teh", "TEH"]));
    assert_eq!(words(&walk(&mut s, Value::Null)), ["Teh", "teh"], "capitals are never a stop");
    run(&mut s, "spelling.change_all", json!({ "word": "Teh", "to": "the" }));
    assert_eq!([text_of(&s, 1, 1), text_of(&s, 1, 2), text_of(&s, 1, 3)], ["The", "the", "THE"], "RN");
}

#[test]
fn change_replaces_one_finding_and_is_refused_when_the_text_moved_under_it() {
    english();
    let (mut s, _dir) = drawing(&texts(&["teh cat teh"]));
    let done = run(&mut s, "spelling.change", json!({ "id": 1, "start": 8, "end": 11, "word": "teh", "to": "there" }));
    assert_eq!((done["changed"].as_bool(), done["start"].as_u64(), done["end"].as_u64()), (Some(true), Some(8), Some(13)));
    assert_eq!(text_of(&s, 1, 1), "teh cat there");
    let why = refused(&mut s, "spelling.change", json!({ "id": 1, "start": 4, "end": 7, "word": "teh", "to": "x" }));
    assert!(why.contains("changed under the word"), "{why}");
    assert_eq!(text_of(&s, 1, 1), "teh cat there");
    let same = run(&mut s, "spelling.change", json!({ "id": 1, "start": 0, "end": 3, "word": "teh", "to": "teh" }));
    assert_eq!(same["changed"], false);
    assert_eq!(s.history().unwrap().undo_len(), 1, "a change that writes nothing is no step");
}

#[test]
fn a_shape_that_shows_its_masters_text_takes_its_own_and_the_master_keeps_its() {
    english();
    let builder = VsdxBuilder::new()
        .master(MasterSpec::new(2, "Box").shapes(&shape(5, "", "teh cat")))
        .page(page(1, &[1, 2].map(|id| shape_with(id, r#" Type="Shape" Master="2""#, "")).concat()));
    let (mut s, _dir) = open(builder);
    assert_eq!(walk(&mut s, Value::Null).iter().map(|f| f.1).collect::<Vec<_>>(), [1, 2], "RN");
    run(&mut s, "spelling.change", json!({ "id": 1, "start": 0, "end": 3, "word": "teh", "to": "the" }));
    assert_eq!((text_of(&s, 1, 1).as_str(), text_of(&s, 1, 2).as_str()), ("the cat", "teh cat"));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(text_of(&s, 1, 1), "teh cat");
}

#[test]
fn a_field_splits_a_word_and_is_not_a_character_of_the_shape() {
    english();
    let text = r#"te<fld IX="0">h</fld> wrod"#;
    let (mut s, _dir) = drawing(&shape(1, r#"<Section N="Field"><Row IX="0"><Cell N="Value" V="h" U="STR"/></Row></Section>"#, text));
    let found = walk(&mut s, Value::Null);
    assert_eq!(words(&found), ["te", "wrod"], "E2");
    let answer = run(&mut s, "spelling.next", json!({ "from": { "page": 1, "id": 1, "at": 2 } }));
    assert_eq!((answer["found"]["start"].as_u64(), answer["found"]["end"].as_u64()), (Some(3), Some(7)), "counted without the field: {answer}");
}

#[test]
fn delete_removes_the_second_word_and_the_space_before_it() {
    english();
    let (mut s, _dir) = drawing(&texts(&["the the cat", "the the"]));
    let found = walk(&mut s, Value::Null);
    assert_eq!(found.len(), 2);
    let first = run(&mut s, "spelling.next", json!({}));
    assert_eq!((first["found"]["kind"].as_str(), first["found"]["suggestions"].clone()), (Some("repeated"), json!([])), "{first}");
    let done = run(&mut s, "spelling.delete", json!({ "id": 1, "start": 4, "end": 7, "word": "the" }));
    assert_eq!((done["changed"].as_bool(), done["start"].as_u64()), (Some(true), Some(3)), "V9");
    assert_eq!(text_of(&s, 1, 1), "the cat");
    let why = refused(&mut s, "spelling.delete", json!({ "id": 1, "start": 0, "end": 3, "word": "the" }));
    assert!(why.contains("not a repeated word"), "{why}");
}

#[test]
fn delete_all_removes_every_repeat_of_the_word_in_one_step() {
    english();
    let (mut s, _dir) = drawing(&texts(&["the  the the", "a the the dog", "The The"]));
    let done = run(&mut s, "spelling.delete_all", json!({ "word": "the" }));
    assert_eq!((done["occurrences"].as_u64(), done["shapes"].as_u64()), (Some(4), Some(3)));
    assert_eq!([text_of(&s, 1, 1), text_of(&s, 1, 2), text_of(&s, 1, 3)], ["the", "a the dog", "The"]);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(text_of(&s, 1, 1), "the  the the");
}

#[test]
fn ignore_all_leaves_a_word_until_another_drawing_is_opened() {
    english();
    let (mut s, dir) = drawing(&texts(&["teh cat", "a teh dog"]));
    assert_eq!(walk(&mut s, Value::Null).len(), 2);
    run(&mut s, "spelling.ignore_all", json!({ "word": "Teh" }));
    assert!(walk(&mut s, Value::Null).is_empty(), "V3");
    assert_eq!(run(&mut s, "spelling.ignored", json!({}))["words"], json!(["Teh"]));
    assert_eq!(text_of(&s, 1, 1), "teh cat", "nothing is written");
    assert!(!s.is_dirty());
    run(&mut s, "file.open", json!({ "path": dir.path("a.vsdx") }));
    assert_eq!(walk(&mut s, Value::Null).len(), 2, "gone after a reopen");
    assert_eq!(run(&mut s, "spelling.ignored", json!({}))["words"], json!([]));
}

#[test]
fn a_change_of_a_shape_on_a_locked_layer_is_refused_and_change_all_leaves_it() {
    english();
    let layers = r#"<Section N="Layer"><Row IX="0"><Cell N="Name" V="L"/><Cell N="Lock" V="1"/></Row></Section>"#;
    let shapes = shape(1, r#"<Cell N="LayerMember" V="0"/>"#, "teh") + &shape(2, "", "teh");
    let (mut s, _dir) = open(VsdxBuilder::new().page(page(1, &shapes).sheet(&format!("{PAGE_SHEET}{layers}"))));
    assert_eq!(run(&mut s, "spelling.next", json!({}))["found"]["locked"], true);
    let why = refused(&mut s, "spelling.change", json!({ "id": 1, "start": 0, "end": 3, "word": "teh", "to": "the" }));
    assert!(why.contains("layer"), "{why}");
    let done = run(&mut s, "spelling.change_all", json!({ "word": "teh", "to": "the" }));
    assert_eq!((done["occurrences"].as_u64(), done["locked"].as_u64()), (Some(1), Some(1)));
    assert_eq!(done["says"], "1 word on a locked layer was left as it is");
    assert_eq!((text_of(&s, 1, 1).as_str(), text_of(&s, 1, 2).as_str()), ("teh", "the"));
}

#[test]
fn change_all_in_one_language_leaves_the_others() {
    dictionary("en-US", ENGLISH);
    dictionary("de-DE", ENGLISH);
    let rows = |language: &str| format!(r#"<Section N="Character"><Row IX="0"><Cell N="LangID" V="{language}"/></Row></Section>"#);
    let shapes = shape(1, &rows("de-DE"), "teh") + &shape(2, &rows("en-US"), "teh");
    let (mut s, _dir) = drawing(&shapes);
    let done = run(&mut s, "spelling.change_all", json!({ "word": "teh", "to": "the", "language": "de-DE" }));
    assert_eq!(done["occurrences"], 1);
    assert_eq!((text_of(&s, 1, 1).as_str(), text_of(&s, 1, 2).as_str()), ("the", "teh"));
    assert!(refused(&mut s, "spelling.change_all", json!({ "word": "two words", "to": "x" })).contains("one word"));
    assert!(refused(&mut s, "spelling.change_all", json!({ "word": "teh", "to": "a\u{1}" })).contains("control"));
}

#[test]
fn every_refusal_is_in_words() {
    english();
    let mut s = Session::isolated();
    for id in ["spelling.next", "spelling.check", "spelling.change_all"] {
        assert!(refused(&mut s, id, json!({ "word": "a", "to": "b" })).len() > 3);
    }
}

#[test]
fn change_all_says_where_the_walk_goes_on_from_when_the_text_before_it_grew() {
    english();
    let (mut s, _dir) = drawing(&texts(&["teh teh teh cat", "a teh"]));
    let resume = json!({ "page": 1, "id": 1, "at": 7 });
    let until = json!({ "page": 1, "id": 2, "at": 0 });
    let done = run(&mut s, "spelling.change_all", json!({ "word": "teh", "to": "there", "resume": resume, "until": until }));
    assert_eq!(text_of(&s, 1, 1), "there there there cat");
    assert_eq!((done["resume"]["at"].as_u64(), done["resume"]["id"].as_u64()), (Some(11), Some(1)), "after the second word: {done}");
    assert_eq!(done["until"]["at"].as_u64(), Some(0), "another shape's place does not move: {done}");
}

#[test]
fn delete_all_says_where_the_walk_goes_on_from_when_words_before_it_went() {
    english();
    let (mut s, _dir) = drawing(&texts(&["the the cat the the dog the the"]));
    let done = run(&mut s, "spelling.delete_all", json!({ "word": "the", "resume": { "page": 1, "id": 1, "at": 19 } }));
    assert_eq!(text_of(&s, 1, 1), "the cat the dog the");
    assert_eq!(done["resume"]["at"].as_u64(), Some(11), "two repeats went before it: {done}");
}
