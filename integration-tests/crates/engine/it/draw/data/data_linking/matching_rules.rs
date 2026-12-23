//! Link Data compares what a column shows with what a shape holds without regard to letter case or to blanks at the end, as the reference does,
//! through `Session::execute` as the control channel, the CLI and MCP call it. All values are invented.

use std::sync::Arc;

use diacraft_doc::data_sets::ColumnType;
use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use super::{import, linked_to, rect, steps, undo_name};
use crate::blank_session;
use crate::draw::data::hyperlinks::edit_shape;
use crate::draw::data::shapedata::define;
use crate::run;

/// A data set with the one column Key and a row for each of `values`.
fn keys(s: &mut Session, values: &[&str]) -> u32 {
    let rows: Vec<[&str; 1]> = values.iter().map(|v| [*v]).collect();
    let rows: Vec<&[&str]> = rows.iter().map(|r| &r[..]).collect();
    import(s, "Keys", &[("Key", ColumnType::String)], &rows)
}

/// Rectangles in a line, each with the text given (none for an empty one).
fn shapes_saying(s: &mut Session, texts: &[&str]) -> Vec<u32> {
    let mut ids = Vec::new();
    for (n, text) in texts.iter().enumerate() {
        let id = rect(s, 1.0 + f64::from(u32::try_from(n).unwrap()) * 1.5);
        if !text.is_empty() {
            run(s, "shape.set_text", json!({"id": id, "text": text}));
        }
        ids.push(id);
    }
    ids
}

fn autolink(s: &mut Session, set: u32, rule: Json) -> Json {
    run(s, "data.autolink", json!({"set": set, "rules": [rule]}))
}

fn text_rule() -> Json {
    json!({"column": "Key", "to": "text"})
}

fn pairs(shapes_rows: &[(u32, u32)]) -> Json {
    json!(shapes_rows.iter().map(|&(shape, row)| json!({"shape": shape, "row": row})).collect::<Vec<_>>())
}

/// The texts `a-1`, `A-2 ` with a blank after it, `A-3`, `Z` and none, over the keys A-1, A-2 and A-3.
#[test]
fn letter_case_and_blanks_at_the_end_make_no_difference() {
    let mut s = blank_session();
    let set = keys(&mut s, &["A-1", "A-2", "A-3"]);
    let ids = shapes_saying(&mut s, &["a-1", "A-2 ", "A-3", "Z", ""]);
    let before = steps(&s);
    let answer = autolink(&mut s, set, text_rule());
    assert_eq!(answer["linked"], pairs(&[(ids[0], 1), (ids[1], 2), (ids[2], 3)]), "{answer}");
    assert_eq!(answer["unmatched"], json!(2), "{answer}");
    assert_eq!(steps(&s), before + 1);
    assert_eq!(undo_name(&s).as_deref(), Some("Automatically Link"));
    for (row, id) in [(1, ids[0]), (2, ids[1]), (3, ids[2])] {
        assert_eq!(linked_to(&mut s, set, row), [id], "row {row}");
    }
}

/// Project rules: a blank before the text counts, a text of blanks alone matches nothing, and a value of blanks alone matches no text.
#[test]
fn a_blank_before_the_text_counts_and_blanks_alone_match_nothing() {
    let mut s = blank_session();
    let set = keys(&mut s, &["A-3", "   ", "Tab"]);
    let ids = shapes_saying(&mut s, &[" A-3", "  ", "tab \u{a0}", "\u{a0}"]);
    let answer = autolink(&mut s, set, text_rule());
    assert_eq!(answer["linked"], pairs(&[(ids[2], 3)]), "only the text that is the value but for its end: {answer}");
    assert_eq!(answer["unmatched"], json!(3), "{answer}");
}

/// Project rule: two rows that differ in case alone, and the text of either, link to the lowest row id.
#[test]
fn rows_that_differ_in_case_alone_give_the_lowest_row_id() {
    let mut s = blank_session();
    let set = keys(&mut s, &["B-1", "b-1"]);
    let ids = shapes_saying(&mut s, &["B-1", "b-1", "B-1  "]);
    let answer = autolink(&mut s, set, text_rule());
    assert_eq!(answer["linked"], pairs(&[(ids[0], 1), (ids[1], 1), (ids[2], 1)]), "{answer}");
    assert!(linked_to(&mut s, set, 2).is_empty(), "row 2 is nobody's");
}

/// Each character becomes its own Unicode lowercase: the capital sigma of the end of a word is a sigma, not a final one.
#[test]
fn each_character_is_compared_as_its_own_lowercase() {
    let mut s = blank_session();
    let set = keys(&mut s, &["\u{c9}COLE", "\u{39f}\u{394}\u{39f}\u{3a3}", "Stra\u{df}e"]);
    let ids = shapes_saying(&mut s, &["\u{e9}cole", "\u{3bf}\u{3b4}\u{3bf}\u{3c3}", "STRASSE"]);
    let answer = autolink(&mut s, set, text_rule());
    assert_eq!(answer["linked"], pairs(&[(ids[0], 1), (ids[1], 2)]), "{answer}");
    assert_eq!(answer["unmatched"], json!(1), "a sharp s is not two s: {answer}");
}

/// The same comparison for a Shape Data field, by its label, and for a shape's name.
#[test]
fn a_fields_value_and_a_shapes_name_are_compared_the_same_way() {
    let mut s = blank_session();
    let set = keys(&mut s, &["A-1", "A-2", "A-3"]);
    let ids = shapes_saying(&mut s, &["", "", ""]);
    define(&mut s, ids[0], json!([{"label": "Tag", "name": "Tag", "type": "string", "value": "a-3 "}]));
    let answer = autolink(&mut s, set, json!({"column": "Key", "to": "field", "label": "Tag"}));
    assert_eq!(answer["linked"], pairs(&[(ids[0], 3)]), "{answer}");

    edit_shape(&mut s, ids[1], |shape| shape.name = Some(Arc::from("a-2  ")));
    let answer = run(&mut s, "data.autolink", json!({"set": set, "rules": [{"column": "Key", "to": "name"}], "shapes": [ids[1]]}));
    assert_eq!(answer["linked"], pairs(&[(ids[1], 2)]), "{answer}");
}

/// A and B link to rows 1 and 2, C does not; with Replace existing links off, a shape linked before to row 3 stays there.
#[test]
fn link_data_replaces_a_link_only_when_it_is_told_to() {
    let mut s = blank_session();
    let set = keys(&mut s, &["A-1", "A-2", "A-3"]);
    let ids = shapes_saying(&mut s, &["A-1", "a-2", "B-9"]);
    let answer = autolink(&mut s, set, text_rule());
    assert_eq!(answer["linked"], pairs(&[(ids[0], 1), (ids[1], 2)]), "{answer}");
    assert!(linked_to(&mut s, set, 3).is_empty(), "C is not linked");

    run(&mut s, "data.link", json!({"set": set, "row": 3, "shapes": [ids[0]], "replace": true}));
    let kept = run(&mut s, "data.autolink", json!({"set": set, "rules": [text_rule()], "replace": false}));
    assert_eq!(kept["kept"], json!([ids[0]]), "{kept}");
    assert_eq!(linked_to(&mut s, set, 3), [ids[0]], "A stays on row 3");
}
