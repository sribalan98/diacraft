//! The walk of the Spelling command: its order, its start and end, what it skips, its budgets and a shape that goes
//! from under it.

use diacraft_engine::Session;
use diacraft_testkit::package::{MasterSpec, VsdxBuilder};
use serde_json::{Value, json};

use crate::proof::proof_common::*;
use crate::run;

/// The drawing: A `wrod` on page 1, B `teh` on page 2, C `recieve` on background page 3, a master's `mispel`, Shape Data `speling` on A and the comment `typo` on B.
fn v4() -> (Session, crate::support::native_common::Dir) {
    english();
    let data = r#"<Section N="Property"><Row N="Note"><Cell N="Value" V="speling" U="STR"/><Cell N="Label" V="Note"/></Row></Section>"#;
    let builder = VsdxBuilder::new()
        .master(MasterSpec::new(2, "Box").shapes(&shape(5, "", "mispel")))
        .page(page(1, &shape(1, data, "wrod")))
        .page(page(2, &shape(2, "", "teh")))
        .page(background(3, &shape(3, "", "recieve")));
    let (mut s, dir) = open(builder);
    run(&mut s, "comment.add", json!({ "page": 2, "id": 2, "text": "typo" }));
    (s, dir)
}

#[test]
fn the_walk_reads_every_shapes_text_on_the_foreground_pages_then_the_background_ones() {
    let (mut s, _dir) = v4();
    let found = walk(&mut s, Value::Null);
    assert_eq!(words(&found), ["wrod", "teh", "recieve"]);
    assert_eq!(found[2].0, 3, "the background page is last");
}

#[test]
fn the_walk_starts_where_it_is_told_and_comes_back_round_to_there() {
    let (mut s, _dir) = v4();
    let found = walk(&mut s, json!({ "page": 2, "id": 2 }));
    assert_eq!(words(&found), ["teh", "recieve", "wrod"], "V5");
}

#[test]
fn a_walk_that_starts_in_the_middle_of_a_text_reads_its_first_part_last() {
    english();
    let (mut s, _dir) = drawing(&texts(&["teh cat wrod dog", "speling"]));
    let found = walk(&mut s, json!({ "page": 1, "id": 1, "at": 4 }));
    assert_eq!(words(&found), ["wrod", "speling", "teh"]);
}

#[test]
fn hidden_text_is_not_read_and_locked_text_is_read_and_not_edited() {
    english();
    let layers = r#"<Section N="Layer"><Row IX="0"><Cell N="Name" V="L"/><Cell N="Visible" V="0"/></Row></Section>"#;
    let shapes = [
        shape(1, r#"<Cell N="LayerMember" V="0"/>"#, "teh"),
        shape(2, r#"<Cell N="HideText" V="1"/>"#, "teh"),
        shape(3, r#"<Cell N="LockTextEdit" V="1"/>"#, "teh"),
        shape(4, r#"<Cell N="NoProofing" V="1"/>"#, "teh"),
    ]
    .concat();
    let sheet = format!("{PAGE_SHEET}{layers}");
    let (mut s, _dir) = open(VsdxBuilder::new().page(page(1, &shapes).sheet(&sheet)));
    let answer = run(&mut s, "spelling.next", json!({}));
    assert_eq!((answer["found"]["id"].as_u64(), answer["found"]["locked"].as_bool()), (Some(3), Some(true)), "{answer}");
    assert_eq!(walk(&mut s, Value::Null).len(), 1);
    let why = refused(&mut s, "spelling.change", json!({ "id": 3, "start": 0, "end": 3, "word": "teh", "to": "the" }));
    assert!(why.contains("locked"), "{why}");
    assert_eq!(text_of(&s, 1, 3), "teh");
}

#[test]
fn a_shape_with_no_text_or_white_space_only_adds_nothing() {
    english();
    let (mut s, _dir) = drawing(&texts(&["", "   \n  ", "teh"]));
    assert_eq!(walk(&mut s, Value::Null), [(1, 3, "teh".to_owned())]);
}

#[test]
fn a_group_is_read_before_its_members_back_to_front() {
    english();
    let inner = shape(12, "", "wrod") + &shape(13, "", "speling");
    let group = diacraft_testkit::package::shape_with(11, r#" Type="Group""#, &format!("<Text>mispel</Text><Shapes>{inner}</Shapes>"));
    let (mut s, _dir) = drawing(&format!("{}{group}{}", shape(1, "", "teh"), shape(2, "", "recieve")));
    assert_eq!(words(&walk(&mut s, Value::Null)), ["teh", "mispel", "wrod", "speling", "recieve"]);
}

#[test]
fn a_shape_gone_from_under_the_position_resumes_at_the_start_of_its_page() {
    english();
    let (mut s, _dir) = open(VsdxBuilder::new().page(page(1, &texts(&["teh", "wrod"]))).page(page(2, &texts(&["speling"]))));
    let first = run(&mut s, "spelling.next", json!({}));
    let second = run(&mut s, "spelling.next", json!({ "from": first["resume"], "until": first["until"] }));
    assert_eq!(second["found"]["word"], "wrod");
    run(&mut s, "shape.delete", json!({ "page": 1, "ids": [2] }));
    let third = run(&mut s, "spelling.next", json!({ "from": second["resume"], "until": second["until"] }));
    assert_eq!(third["found"]["word"], "teh", "page 1 is read again from its start, as the position of its gone shape says");
    let fourth = run(&mut s, "spelling.next", json!({ "from": third["resume"], "until": third["until"] }));
    assert_eq!(fourth["found"]["word"], "speling", "then the walk goes on to page 2");
}

#[test]
fn a_call_reads_no_more_than_its_budget_and_says_where_to_go_on() {
    english();
    let long = "the cat and the dog ".repeat(2_000);
    let shapes = texts(&[long.as_str(), long.as_str(), long.as_str(), long.as_str(), long.as_str(), "teh"]);
    let (mut s, _dir) = drawing(&shapes);
    let mut calls = 0;
    let mut answer = run(&mut s, "spelling.next", json!({ "budget": 1 }));
    while answer["found"].is_null() {
        assert_eq!((answer["more"].clone(), answer["done"].clone()), (json!(true), json!(false)), "{answer}");
        calls += 1;
        assert!(calls < 10, "{answer}");
        answer = run(&mut s, "spelling.next", json!({ "budget": 1, "from": answer["resume"], "until": answer["until"] }));
    }
    assert_eq!(answer["found"]["word"], "teh");
    assert_eq!(calls, 2, "a budget below 64 KiB counts as 64 KiB: two calls of two 40,000 byte shapes, then the last");
}

#[test]
fn positions_are_refused_in_words_when_they_are_not_positions() {
    english();
    let (mut s, _dir) = drawing(&texts(&["teh"]));
    for from in [json!(3), json!({ "page": 1 }), json!({ "page": 1, "id": 1, "word": 2 }), json!({ "page": 1, "id": 1, "wrapped": 1 })] {
        let why = refused(&mut s, "spelling.next", json!({ "from": from }));
        assert!(why.contains("from"), "{why}");
    }
    assert!(refused(&mut s, "spelling.next", json!({ "suggestions": 21 })).contains("20"));
}

#[test]
fn the_answer_of_a_finding_carries_the_word_its_language_and_suggestions() {
    english();
    let (mut s, _dir) = drawing(&texts(&["teh cat"]));
    let answer = run(&mut s, "spelling.next", json!({}));
    let found = &answer["found"];
    assert_eq!(
        (found["page"].as_u64(), found["id"].as_u64(), found["start"].as_u64(), found["end"].as_u64(), found["kind"].as_str()),
        (Some(1), Some(1), Some(0), Some(3), Some("spelling"))
    );
    assert_eq!(found["language"], "en-US");
    assert!(found["suggestions"].as_array().unwrap().iter().any(|w| w == "the"), "{found}");
    assert_eq!(run(&mut s, "spelling.next", json!({ "suggestions": 0 }))["found"]["suggestions"], json!([]));
}
