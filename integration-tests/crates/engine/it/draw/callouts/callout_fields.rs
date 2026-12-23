//! The **data callouts** (S-R8): tied to a shape as the gallery's callouts are, they show the Shape Data rows
//! `callout.fields` picks as label, separator and value, follow a change of the data and a move of the shape, keep the end of their leader when untied or copied alone, undo, and come back
//! from each format.

use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use crate::stencil::store::stencil_extras::shown_text as text;
use crate::support::odg_build::Dir;
use crate::{blank_session, run, snapshot};

const CALLOUTS: [&str; 3] = ["callouts.custom-callout-1", "callouts.custom-callout-2", "callouts.custom-callout-3"];

fn page_id(s: &Session) -> u32 {
    s.document().unwrap().pages.iter().find(|p| !p.background).unwrap().id
}

fn id_of(answer: &Json) -> u32 {
    u32::try_from(answer["id"].as_u64().unwrap()).unwrap()
}

fn tip(s: &mut Session, id: u32) -> (f64, f64) {
    let page = page_id(s);
    let tip = run(s, "callout.list", json!({ "id": id, "page": page }))["tip"].clone();
    (tip[0].as_f64().unwrap(), tip[1].as_f64().unwrap())
}

/// A rectangle with the Shape Data rows Owner (text) and Cost (number), and the data callout `master` beside it, tied to nothing.
fn made(master: &str) -> (Session, u32, u32) {
    let mut s = blank_session();
    let page = page_id(&s);
    let shape = id_of(&run(&mut s, "shape.drop", json!({ "master": "rectangle", "page": page, "x": 3.0, "y": 5.0 })));
    run(
        &mut s,
        "shapedata.define",
        json!({ "id": shape, "fields": [
            { "label": "Owner", "type": "string", "value": "Ada" },
            { "label": "Cost", "type": "number", "value": 12.5 },
        ] }),
    );
    let callout = id_of(&run(&mut s, "shape.drop", json!({ "master": master, "page": page, "x": 6.0, "y": 8.0 })));
    (s, shape, callout)
}

#[test]
fn a_data_callout_is_a_callout_that_ties_to_a_shape_and_shows_the_rows_picked() {
    for master in CALLOUTS {
        let (mut s, shape, c) = made(master);
        let page = page_id(&s);
        let listed = run(&mut s, "callout.list", json!({ "id": c, "page": page }));
        assert_eq!(listed["is_callout"], true, "{master}: its master says so");
        assert_eq!(listed["target"], Json::Null, "{master}");
        let refused = s.execute("callout.fields", &json!({ "id": c, "rows": ["Owner"] })).unwrap_err().to_string();
        assert!(refused.contains("points at no shape"), "{master}: {refused}");
        assert_eq!(run(&mut s, "callout.attach", json!({ "id": c, "target": shape }))["changed"], true);
        let asked = run(&mut s, "callout.fields", json!({ "id": c }));
        assert_eq!(asked["changed"], false, "{master}: a question changes nothing");
        assert_eq!(asked["rows"].as_array().unwrap().len(), 2, "{master}: {asked}");
        assert_eq!(asked["separator"], ": ", "{master}");
        let before = snapshot(&s).undo_steps;
        let set = run(&mut s, "callout.fields", json!({ "id": c, "rows": ["Owner", "Cost"] }));
        assert_eq!(set["changed"], true, "{master}");
        assert_eq!(snapshot(&s).undo_steps, before + 1, "{master}: one undo step");
        assert_eq!(text(&s, c), "Owner: Ada\nCost: 12.5", "{master}");
        // The same choice again is no step.
        assert_eq!(run(&mut s, "callout.fields", json!({ "id": c, "rows": ["Owner", "Cost"] }))["changed"], false, "{master}");
        assert_eq!(snapshot(&s).undo_steps, before + 1, "{master}");
        // Without labels, in the other order.
        run(&mut s, "callout.fields", json!({ "id": c, "rows": ["Cost", "Owner"], "labels": false }));
        assert_eq!(text(&s, c), "12.5\nAda", "{master}");
        run(&mut s, "callout.fields", json!({ "id": c, "labels": true, "separator": " = " }));
        assert_eq!(text(&s, c), "Cost = 12.5\nOwner = Ada", "{master}");
        // A change of the shape's data shows at once.
        run(&mut s, "shapedata.set", json!({ "id": shape, "row": "Owner", "value": "Grace" }));
        assert_eq!(text(&s, c), "Cost = 12.5\nOwner = Grace", "{master}");
        run(&mut s, "edit.undo", json!({}));
        assert_eq!(text(&s, c), "Cost = 12.5\nOwner = Ada", "{master}: undo brings the words back");
    }
}

#[test]
fn bad_asks_are_refused_in_words_and_change_nothing() {
    let (mut s, shape, c) = made(CALLOUTS[0]);
    run(&mut s, "callout.attach", json!({ "id": c, "target": shape }));
    let before = snapshot(&s);
    for params in [
        json!({ "id": c, "rows": ["Missing"] }),
        json!({ "id": c, "rows": "Owner" }),
        json!({ "id": c, "separator": "a separator much too long" }),
        json!({ "id": c, "separator": "a\nb" }),
        json!({ "id": c, "labels": "yes" }),
        json!({ "id": shape, "rows": [] }),
    ] {
        let refused = s.execute("callout.fields", &params).expect_err(&params.to_string()).to_string();
        assert!(!refused.is_empty(), "{params}");
    }
    assert_eq!(snapshot(&s).document, before.document);
}

#[test]
fn the_leader_follows_the_shape_and_an_untied_or_copied_callout_keeps_its_end() {
    let (mut s, shape, c) = made(CALLOUTS[0]);
    let free = tip(&mut s, c);
    run(&mut s, "callout.attach", json!({ "id": c, "target": shape }));
    let tied = tip(&mut s, c);
    assert!(tied != free, "the end went to the shape's edge");
    run(&mut s, "shape.move", json!({ "ids": [shape], "dx": 1.0, "dy": -0.5 }));
    let moved = tip(&mut s, c);
    assert!((moved.0 - tied.0 - 1.0).abs() < 1e-6 && (moved.1 - tied.1 + 0.5).abs() < 1e-6, "{tied:?} {moved:?}");
    run(&mut s, "callout.detach", json!({ "id": c }));
    let kept = tip(&mut s, c);
    assert!((kept.0 - moved.0).abs() < 1e-6 && (kept.1 - moved.1).abs() < 1e-6, "untied, the end stays: {moved:?} {kept:?}");
    run(&mut s, "callout.attach", json!({ "id": c, "target": shape }));
    run(&mut s, "callout.fields", json!({ "id": c, "rows": ["Owner"] }));
    let copy = run(&mut s, "shape.duplicate", json!({ "ids": [c] }));
    let made = u32::try_from(copy["ids"][0].as_u64().unwrap()).unwrap();
    let page = page_id(&s);
    assert_eq!(
        run(&mut s, "callout.list", json!({ "id": made, "page": page }))["target"],
        Json::Null,
        "a copy of the callout alone points at nothing"
    );
    run(&mut s, "shape.delete", json!({ "ids": [shape] }));
    assert!(s.document().unwrap().find_shape(diacraft_doc::Owner::Page(page), c).is_none(), "the callout went with its shape");
}

#[test]
fn data_callouts_come_back_from_each_format_and_still_show_the_data() {
    for ext in ["diacraft", "vsdx", "odg"] {
        let (mut s, shape, c) = made(CALLOUTS[0]);
        run(&mut s, "callout.attach", json!({ "id": c, "target": shape }));
        run(&mut s, "callout.fields", json!({ "id": c, "rows": ["Owner", "Cost"] }));
        let dir = Dir::new();
        let path = dir.path(&format!("drawing.{ext}"));
        run(&mut s, "file.save_as", json!({ "path": path }));
        let mut back = Session::isolated();
        run(&mut back, "file.open", json!({ "path": path }));
        let page = page_id(&back);
        assert_eq!(text(&back, c), "Owner: Ada\nCost: 12.5", "{ext}");
        let asked = run(&mut back, "callout.fields", json!({ "id": c, "page": page }));
        assert_eq!(asked["chosen"], json!(["Owner", "Cost"]), "{ext}");
        run(&mut back, "shapedata.set", json!({ "id": shape, "row": "Owner", "value": "Grace" }));
        assert_eq!(text(&back, c), "Owner: Grace\nCost: 12.5", "{ext}: the words follow the data after a reopen");
    }
}

#[test]
fn the_page_is_settled_as_often_for_six_rows_picked_for_a_callout_as_for_two() {
    let settles = |rows: usize| {
        let (mut s, shape, c) = made(CALLOUTS[0]);
        let names: Vec<String> = (0..rows).map(|n| format!("Row{n}")).collect();
        let fields: Vec<Json> = names.iter().map(|n| json!({ "label": n, "type": "string", "value": "x" })).collect();
        run(&mut s, "shapedata.define", json!({ "id": shape, "fields": fields }));
        run(&mut s, "callout.attach", json!({ "id": c, "target": shape }));
        diacraft_calc::work::reset();
        run(&mut s, "callout.fields", json!({ "id": c, "rows": names }));
        diacraft_calc::work::commits()
    };
    let (two, six) = (settles(2), settles(6));
    assert!(two > 0 && six <= two, "the page was settled {two} times for 2 rows and {six} times for 6");
}
