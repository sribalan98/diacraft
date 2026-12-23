//! What a save into an `.odg` that was saved or opened before writes: a comment stays on its shape, a formula's new value is written, and a curve goes where its connector went.

use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::support::native_common::opened;
use crate::support::odg_build::Dir;
use crate::{blank_session, run};

/// `s` saved as `name` in `dir`, and the file opened in a session of its own: the answer of the save, and that session.
fn trip(s: &mut Session, dir: &Dir, name: &str) -> (Value, Session) {
    let saved = run(s, "file.save_as", json!({ "path": dir.path(name) }));
    (saved, opened(&dir.path(name)))
}

/// A shape drawn with `tool` through `points` (inches) on page 1.
fn drawn(s: &mut Session, tool: &str, points: &[[f64; 2]]) -> u64 {
    run(s, "shape.draw", json!({ "page": 1, "tool": tool, "points": points }))["id"].as_u64().unwrap()
}

/// What the cell `cell` of shape `id` on page 1 comes to.
fn value(s: &mut Session, id: u64, cell: &str) -> Value {
    run(s, "sheet.cell", json!({ "id": id, "page": 1, "cell": cell }))["value"].clone()
}

/// A comment stays on its shape through each save of an `.odg` in a session, the second as the first: the file holds the shape's own `ID`, and no save here gives a shape another number.
#[test]
fn a_comment_stays_on_its_shape_when_an_odg_is_saved_again() {
    let dir = Dir::new();
    let mut s = blank_session();
    let held = drawn(&mut s, "rectangle", &[[1.0, 1.0], [3.0, 2.0]]);
    run(&mut s, "comment.add", json!({ "page": 1, "id": held, "text": "On the rectangle" }));
    let on = |session: &mut Session| run(session, "comment.list", json!({}))["comments"][0]["shape"].clone();
    let (_, mut first) = trip(&mut s, &dir, "a.odg");
    assert_eq!(on(&mut first), json!(held), "the first save keeps it on the shape");
    drawn(&mut s, "line", &[[1.0, 8.0], [2.0, 8.0]]);
    let saved = run(&mut s, "file.save", json!({}));
    assert_eq!(on(&mut opened(&dir.path("a.odg"))), json!(held), "the second save's warnings: {}", saved["warnings"]);
}

/// A formula that reads another page comes to a new value when that page changes: a save into the opened `.odg` writes the new value, though the formula's text is what it was.
#[test]
fn a_formulas_new_value_is_written_into_an_opened_odg() {
    let dir = Dir::new();
    let mut s = blank_session();
    let id = drawn(&mut s, "rectangle", &[[1.0, 1.0], [3.0, 2.0]]);
    let target = run(&mut s, "page.add", json!({ "name": "Target" }))["id"].clone();
    run(&mut s, "sheet.add_section", json!({ "id": id, "page": 1, "section": "User" }));
    run(&mut s, "sheet.set_cell", json!({ "id": id, "page": 1, "cell": "User.Row_1", "formula": "Pages[Target]!ThePage!PageWidth" }));
    let (_, mut file) = trip(&mut s, &dir, "a.odg");
    run(&mut file, "page.size", json!({ "page": target, "width": 20.0, "height": 20.0 }));
    assert_eq!(value(&mut file, id, "User.Row_1"), json!(20.0), "the session has the new width");
    let (saved, mut back) = trip(&mut file, &dir, "b.odg");
    assert_eq!(value(&mut back, id, "User.Row_1"), json!(20.0), "the save's warnings: {}", saved["warnings"]);
}

/// A curved connector follows a shape that moves in the opened `.odg`, and the save writes its new curve as it writes a new connector's.
#[test]
fn a_curved_connector_of_an_opened_odg_is_written_where_it_went() {
    let dir = Dir::new();
    let mut s = blank_session();
    let from = drawn(&mut s, "rectangle", &[[1.0, 6.0], [2.0, 7.0]]);
    let to = drawn(&mut s, "rectangle", &[[5.0, 2.0], [6.0, 3.0]]);
    let line = run(&mut s, "connector.add", json!({ "page": 1, "from": { "id": from }, "to": { "id": to } }))["id"].clone();
    run(&mut s, "connector.style", json!({ "ids": [line], "style": "curved" }));
    let (_, mut file) = trip(&mut s, &dir, "a.odg");
    run(&mut file, "shape.move", json!({ "ids": [to], "dx": 0.7, "dy": -0.9 }));
    let saved = run(&mut file, "file.save", json!({}));
    assert_eq!(saved["warnings"], json!([]), "the route is written, not kept as it was");
}

/// A fit of the page to the drawing is saved, undone and saved again beside a shape that has its data graphic: the group's frame stands where the file had it.
#[test]
fn a_fit_of_the_page_that_is_undone_after_a_save_is_saved_beside_a_data_graphic() {
    let dir = Dir::new();
    let mut s = blank_session();
    let id = drawn(&mut s, "rectangle", &[[1.0, 6.0], [3.0, 7.0]]);
    run(&mut s, "data_graphic.apply", json!({ "design": "reef-beads", "ids": [id] }));
    let (_, mut file) = trip(&mut s, &dir, "a.odg");
    let pin = |session: &mut Session| (value(session, id, "PinX"), value(session, id, "PinY"));
    let was = pin(&mut file);
    run(&mut file, "page.fit_to_drawing", json!({}));
    run(&mut file, "file.save", json!({}));
    run(&mut file, "edit.undo", json!({}));
    assert_eq!(pin(&mut file), was, "the undo puts the shape back");
    let saved = run(&mut file, "file.save", json!({}));
    let back = pin(&mut opened(&dir.path("a.odg")));
    for (got, want) in [(&back.0, &was.0), (&back.1, &was.1)] {
        assert!(
            (got.as_f64().unwrap() - want.as_f64().unwrap()).abs() < 1e-6,
            "{back:?} against {was:?}, the save's warnings: {}",
            saved["warnings"]
        );
    }
}
