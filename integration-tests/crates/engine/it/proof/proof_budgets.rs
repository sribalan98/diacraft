//! The budgets of the walk as counts: shapes visited and bytes read, never time.

use diacraft_testkit::package::{VsdxBuilder, shape_with};
use serde_json::{Value, json};

use crate::proof::proof_common::*;
use crate::run;

/// A shape of the least cells that has `text`.
fn small(id: u32, text: &str) -> String {
    let body = r#"<Cell N="PinX" V="1"/><Cell N="PinY" V="1"/><Cell N="Width" V="1"/><Cell N="Height" V="1"/>"#;
    let text = if text.is_empty() { String::new() } else { format!("<Text>{text}</Text>") };
    shape_with(id, r#" Type="Shape""#, &format!("{body}{text}"))
}

fn checked(s: &mut diacraft_engine::Session) -> (u64, u64, u64) {
    let c = s.proofing_counts();
    (c.shapes, c.bytes, c.cache_hits)
}

#[test]
fn a_walk_over_thirty_thousand_shapes_takes_calls_of_bounded_work() {
    english();
    let mut shapes: String = (1..30_000).map(|id| small(id, &format!("the cat and the dog {id}"))).collect();
    shapes.push_str(&small(30_000, "teh"));
    let (mut s, _dir) = open(VsdxBuilder::new().page(page(1, &shapes)));
    let mut answer = run(&mut s, "spelling.next", json!({ "budget": 65_536 }));
    let mut calls = 1;
    let mut seen = checked(&mut s);
    assert!(seen.1 <= 65_536 + 64, "one call reads no more than its budget and a shape: {seen:?}");
    while answer["found"].is_null() {
        answer = run(&mut s, "spelling.next", json!({ "budget": 65_536, "from": answer["resume"], "until": answer["until"] }));
        calls += 1;
        let now = checked(&mut s);
        assert!(now.1 - seen.1 <= 65_536 + 64 && now.0 - seen.0 <= 50_000, "{now:?} after {seen:?}");
        seen = now;
        assert!(calls < 30, "{answer}");
    }
    assert_eq!(answer["found"]["id"], 30_000);
    assert_eq!(seen.0, 30_000, "each shape visited once");
    assert!(calls >= 9, "700,000 bytes in calls of 64 KiB: {calls}");
}

#[test]
fn a_call_visits_no_more_than_fifty_thousand_shapes() {
    english();
    let mut shapes: String = (1..=50_005).map(|id| small(id, "")).collect();
    shapes.push_str(&small(60_000, "teh"));
    let (mut s, _dir) = open(VsdxBuilder::new().page(page(1, &shapes)));
    let first = run(&mut s, "spelling.next", json!({}));
    assert_eq!((first["more"].clone(), first["found"].clone()), (json!(true), Value::Null), "{first}");
    assert_eq!(checked(&mut s).0, 50_000);
    let second = run(&mut s, "spelling.next", json!({ "from": first["resume"], "until": first["until"] }));
    assert_eq!(second["found"]["id"], 60_000);
}

#[test]
fn a_second_walk_reads_what_was_kept() {
    english();
    let (mut s, _dir) = drawing(&texts(&["the cat", "a dog", "one two", "teh"]));
    assert_eq!(walk(&mut s, Value::Null).len(), 1);
    let first = checked(&mut s);
    assert_eq!(walk(&mut s, Value::Null).len(), 1);
    let second = checked(&mut s);
    assert_eq!(second.1, first.1, "no byte is read by the engine again");
    assert!(second.2 > first.2, "{second:?} after {first:?}");
    run(&mut s, "dictionary.add_word", json!({ "word": "zork" }));
    assert_eq!(walk(&mut s, Value::Null).len(), 1);
    assert!(checked(&mut s).1 > second.1, "a changed word list changes every key");
}
