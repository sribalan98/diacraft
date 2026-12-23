//! One link given to several shapes at once (`hyperlink.add`), as Insert, Links, Link does with more than one shape selected ("With
//! several shapes"). The two rectangles are linked in **one undo step**, "Insert Hyperlinks", and one Undo clears both.
//!
//! Provisional: the links are **added**: a shape keeps the links it holds and gains the new ones after
//! them. A shape on a locked layer is passed over and named in `skipped`; with every shape named on one the call is refused in words.

use diacraft_doc::{Document, Owner, RowKey, SectionKey};
use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use crate::draw::shapes::edit::{doc, drop_shape};
use crate::{bad_params_msg, blank_session, check_session, run, snapshot};

const WEB: &str = "https://example.org/start";

/// The names of the rows of the `Hyperlink` section of shape `id` on page 1, in order.
fn row_names(d: &Document, id: u32) -> Vec<String> {
    let at = d.find_shape(Owner::Page(1), id).expect("the shape");
    let shape = d.shape(&at).expect("the shape");
    shape
        .sheet
        .section(&SectionKey::new("Hyperlink", None))
        .map(|s| s.rows.iter().filter_map(|r| r.name.as_ref().map(|n| n.to_string())).collect())
        .unwrap_or_default()
}

/// What a cell of a row of the `Hyperlink` section holds, as text.
fn cell(d: &Document, id: u32, row: &str, name: &str) -> Option<String> {
    let at = d.find_shape(Owner::Page(1), id)?;
    let shape = d.shape(&at)?;
    let section = shape.sheet.section(&SectionKey::new("Hyperlink", None))?;
    let row = section.row(&RowKey::name(row))?;
    row.cells.get(name).and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned())
}

fn links_of(s: &mut Session, id: u32) -> Vec<Json> {
    run(s, "hyperlink.list", json!({"id": id}))["links"].as_array().unwrap().clone()
}

/// The words `hyperlink.add` is refused with, as bad parameters.
fn refused(s: &mut Session, params: Json) -> String {
    let e = s.execute("hyperlink.add", &params).expect_err("the call is refused");
    bad_params_msg(&e).to_owned()
}

fn two_rectangles() -> (Session, u32, u32) {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "rectangle", 2.0, 3.0);
    let b = drop_shape(&mut s, "rectangle", 5.0, 3.0);
    (s, a, b)
}

/// Two rectangles selected, one link typed, OK. Both are linked, in one undo step named "Insert Hyperlinks", and one Undo clears both.
#[test]
fn two_rectangles_gain_the_link_in_one_undo_step_and_one_undo_clears_both() {
    let (mut s, a, b) = two_rectangles();
    let steps = s.history().unwrap().undo_len();
    let answer = run(&mut s, "hyperlink.add", json!({"ids": [a, b], "links": [{"address": WEB, "description": "Start"}]}));
    assert_eq!(answer["page"], 1);
    assert_eq!(answer["ids"], json!([a, b]), "both shapes were linked: {answer}");
    assert_eq!(answer["skipped"], json!([]), "{answer}");
    assert_eq!(answer["added"], 2, "one link on each of two shapes: {answer}");
    for id in [a, b] {
        let links = links_of(&mut s, id);
        assert_eq!(links.len(), 1, "shape {id}: {links:?}");
        assert_eq!((links[0]["address"].as_str(), links[0]["description"].as_str()), (Some(WEB), Some("Start")));
        assert_eq!(row_names(doc(&s), id), ["Row_1"]);
    }
    assert_eq!(s.history().unwrap().undo_len(), steps + 1, "two shapes, one step");
    assert_eq!(s.history().unwrap().next_undo_label(), Some("Insert Hyperlinks"));
    run(&mut s, "edit.undo", json!({}));
    assert!(links_of(&mut s, a).is_empty() && links_of(&mut s, b).is_empty(), "one Undo cleared both");
    run(&mut s, "edit.redo", json!({}));
    assert_eq!((links_of(&mut s, a).len(), links_of(&mut s, b).len()), (1, 1));
    check_session(&s).unwrap();
}

/// A shape that already holds a link keeps it, as it was and first, and gains the new one after it, in a row of a new name.
#[test]
fn a_shape_that_holds_a_link_keeps_it_and_gains_the_new_one_after_it() {
    let (mut s, a, b) = two_rectangles();
    run(&mut s, "hyperlink.set", json!({"id": a, "links": [{"address": "mailto:me@example.org", "description": "Mail", "default": true}]}));
    run(&mut s, "hyperlink.add", json!({"ids": [a, b], "links": [{"address": WEB}]}));
    let links = links_of(&mut s, a);
    assert_eq!(links.len(), 2, "{links:?}");
    assert_eq!(
        (links[0]["name"].as_str(), links[0]["address"].as_str(), links[0]["description"].as_str(), links[0]["default"].as_bool()),
        (Some("Row_1"), Some("mailto:me@example.org"), Some("Mail"), Some(true)),
        "the link that was there is kept as it was"
    );
    assert_eq!((links[1]["name"].as_str(), links[1]["address"].as_str(), links[1]["default"].as_bool()), (Some("Row_2"), Some(WEB), Some(false)));
    assert_eq!(row_names(doc(&s), b), ["Row_1"], "each shape names its own rows");
    assert_eq!(cell(doc(&s), b, "Row_1", "Address").as_deref(), Some(WEB));
}

/// A link added as the default is the shape's default from then on: the Default of the link that was the default is cleared, so that one link is the default.
#[test]
fn a_new_default_link_takes_the_default_from_the_links_already_there() {
    let (mut s, a, b) = two_rectangles();
    run(&mut s, "hyperlink.set", json!({"id": a, "links": [{"address": "https://old.example/", "default": true}]}));
    run(&mut s, "hyperlink.add", json!({"ids": [a, b], "links": [{"address": WEB, "default": true}]}));
    let links = links_of(&mut s, a);
    assert_eq!(
        links.iter().map(|l| (l["address"].as_str().unwrap(), l["default"].as_bool().unwrap())).collect::<Vec<_>>(),
        [("https://old.example/", false), (WEB, true)]
    );
    assert_eq!(links_of(&mut s, b)[0]["default"], true);
    let before = snapshot(&s);
    let msg = refused(&mut s, json!({"ids": [a], "links": [{"address": WEB, "default": true}, {"sub_address": "Page-1", "default": true}]}));
    assert!(msg.contains("only one link can be the default"), "{msg}");
    assert_eq!(snapshot(&s), before, "a refusal changes nothing");
}

/// One shape named is a shape that gains the link; a shape named twice gains it once.
#[test]
fn one_shape_named_gains_the_link_and_a_shape_named_twice_gains_it_once() {
    let (mut s, a, b) = two_rectangles();
    let answer = run(&mut s, "hyperlink.add", json!({"ids": [a, a], "links": [{"sub_address": "Page-1"}]}));
    assert_eq!(answer["ids"], json!([a]));
    assert_eq!(links_of(&mut s, a).len(), 1);
    assert!(links_of(&mut s, b).is_empty(), "a shape not named is left as it was");
}

/// A page with the layers `Open` and `Frozen` (locked) and three rectangles: the second on `Frozen`, the others on `Open`.
fn with_a_locked_shape() -> (Session, [u32; 3]) {
    let mut s = blank_session();
    let ids = [(2.0, 3.0), (4.0, 3.0), (6.0, 3.0)].map(|(x, y)| drop_shape(&mut s, "rectangle", x, y));
    run(&mut s, "layer.add", json!({"name": "Open"}));
    run(&mut s, "layer.add", json!({"name": "Frozen"}));
    run(&mut s, "layer.assign", json!({"ids": [ids[0], ids[2]], "layers": ["Open"]}));
    run(&mut s, "layer.assign", json!({"ids": [ids[1]], "layers": ["Frozen"]}));
    run(&mut s, "layer.set", json!({"layer": "Frozen", "lock": true}));
    (s, ids)
}

/// A shape on a locked layer is passed over, and the answer names it with the reason: the others gain the link, in one step.
#[test]
fn a_shape_on_a_locked_layer_is_passed_over_and_named_in_skipped() {
    let (mut s, [a, frozen, c]) = with_a_locked_shape();
    let steps = s.history().unwrap().undo_len();
    let answer = run(&mut s, "hyperlink.add", json!({"ids": [a, frozen, c], "links": [{"address": WEB}]}));
    assert_eq!(answer["ids"], json!([a, c]), "{answer}");
    let skipped = answer["skipped"].as_array().unwrap();
    assert_eq!(skipped.len(), 1, "{answer}");
    assert_eq!(skipped[0]["id"], frozen);
    let why = skipped[0]["why"].as_str().unwrap();
    assert!(why.contains("\"Frozen\"") && why.contains("locked"), "{why}");
    assert!(links_of(&mut s, frozen).is_empty(), "the shape on the locked layer was not changed");
    assert_eq!((links_of(&mut s, a).len(), links_of(&mut s, c).len()), (1, 1));
    assert_eq!(s.history().unwrap().undo_len(), steps + 1);
    check_session(&s).unwrap();
}

/// With every shape named on a locked layer there is nothing to link: the call is refused, in the words of the lock, and nothing changes.
#[test]
fn every_shape_named_on_a_locked_layer_refuses_the_call_in_words() {
    let (mut s, [_, frozen, _]) = with_a_locked_shape();
    let before = snapshot(&s);
    let msg = refused(&mut s, json!({"ids": [frozen], "links": [{"address": WEB}]}));
    assert!(msg.contains(&format!("shape {frozen} ")) && msg.contains("\"Frozen\"") && msg.contains("locked"), "{msg}");
    assert_eq!(snapshot(&s), before);
}

/// The call is refused whole, and changes nothing, for a link that goes nowhere, a link that names a row, no link, a shape that is not there, too many links on one shape and
/// more links in all than one call writes.
#[test]
fn the_add_is_refused_whole_for_a_bad_link_an_unknown_shape_or_too_many_links() {
    let (mut s, a, b) = two_rectangles();
    let before = snapshot(&s);
    let msg = refused(&mut s, json!({"ids": [a, b], "links": [{"description": "Nowhere"}]}));
    assert!(msg.contains("needs an address or a sub-address"), "{msg}");
    let msg = refused(&mut s, json!({"ids": [a, b], "links": [{"name": "Row_1", "address": WEB}]}));
    assert!(msg.contains("name"), "a link added is a new row and names none: {msg}");
    let msg = refused(&mut s, json!({"ids": [a, b], "links": []}));
    assert!(msg.contains("at least one link"), "{msg}");
    let msg = refused(&mut s, json!({"ids": [a, 999], "links": [{"address": WEB}]}));
    assert!(msg.contains("999"), "{msg}");
    let msg = refused(&mut s, json!({"ids": [a], "links": [{"address": "bad\u{7}bell"}]}));
    assert!(msg.contains("control characters"), "{msg}");
    assert_eq!(snapshot(&s), before, "no refusal changed anything");
    // A shape holds at most 256 links: one that holds 256 takes no more, and the call names it.
    let full: Vec<Json> = (0..256).map(|n| json!({"address": format!("https://example.org/{n}")})).collect();
    run(&mut s, "hyperlink.set", json!({"id": a, "links": full}));
    let before = snapshot(&s);
    let msg = refused(&mut s, json!({"ids": [b, a], "links": [{"address": WEB}]}));
    assert!(msg.contains(&format!("shape {a} ")) && msg.contains("256"), "{msg}");
    assert_eq!(snapshot(&s), before);
    // The links of one call, counted on each shape, are capped before any shape is read.
    let ids: Vec<u32> = (1..=300).collect();
    let many: Vec<Json> = (0..256).map(|n| json!({"address": format!("https://example.org/{n}")})).collect();
    let msg = refused(&mut s, json!({"ids": ids, "links": many}));
    assert!(msg.contains("65536"), "{msg}");
    // And so is their text: five boxes of 4,096 three-byte characters on 5,000 shapes is past 64 MiB.
    let ids: Vec<u32> = (1..=5000).collect();
    let long = "\u{20ac}".repeat(4096);
    let link = json!({"description": long, "address": long, "sub_address": long, "extra_info": long, "frame": long});
    let msg = refused(&mut s, json!({"ids": ids, "links": [link]}));
    assert!(msg.contains("64 MiB"), "{msg}");
    assert_eq!(snapshot(&s), before);
}

/// The params doc names the keys the command takes, in order (kept here, not in `command_sweep.rs`, which is at its size).
#[test]
fn the_params_doc_names_the_keys_of_hyperlink_add() {
    let keys = diacraft_engine::param_keys(diacraft_engine::find_command("hyperlink.add").unwrap().params).unwrap();
    assert_eq!(keys, ["ids", "links", "page"]);
}

/// The first link of a shape made from a master is the master's row. Taken off, it is a deleted row of the shape, and a new link stands in a row of its own.
#[test]
fn a_link_added_after_the_link_of_the_master_was_taken_off_is_held() {
    let mut s = blank_session();
    let first = drop_shape(&mut s, "rectangle", 2.0, 3.0);
    run(&mut s, "hyperlink.set", json!({"id": first, "links": [{"address": "https://example.org/master"}]}));
    run(&mut s, "master.from_shapes", json!({"stencil": "document", "page": 1, "shapes": [first], "name": "Linked"}));
    let answer = run(&mut s, "shape.drop", json!({"master": "Linked", "stencil": "document", "page": 1, "x": 6.0, "y": 6.0}));
    let instance = answer["id"].as_u64().and_then(|id| u32::try_from(id).ok()).unwrap();
    run(&mut s, "hyperlink.set", json!({"id": instance, "links": []}));

    let answer = s.execute("hyperlink.add", &json!({"ids": [instance], "links": [{"address": WEB}]}));
    assert!(answer.is_ok(), "the link is added: {answer:?}");
    let links = links_of(&mut s, instance);
    assert_eq!(links.iter().map(|l| l["address"].clone()).collect::<Vec<_>>(), [json!(WEB)]);
}
