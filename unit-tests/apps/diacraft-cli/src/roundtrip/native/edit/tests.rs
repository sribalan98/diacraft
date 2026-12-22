use diacraft_engine::Session;
use serde_json::json;

use super::super::{edit_command, first_shape, target};
use super::*;

#[test]
fn the_edits_are_the_commands_of_the_plans_table_with_its_numbers() {
    let mut session = Session::new();
    let mut command = |edit: Edit, shape: Option<u32>| edit_command(&mut session, edit, 3, shape).unwrap();
    assert_eq!(command(Edit::Kind(EditKind::Cell), Some(7)), ("shape.format", json!({ "ids": [7], "page": 3, "weight": 1.23 })));
    assert_eq!(command(Edit::Kind(EditKind::Move), Some(7)), ("shape.move", json!({ "ids": [7], "page": 3, "dx": 0.125, "dy": 0.125 })));
    assert_eq!(command(Edit::Shift(-1.5, 2.0), Some(7)), ("shape.move", json!({ "ids": [7], "page": 3, "dx": -1.5, "dy": 2.0 })));
    assert_eq!(command(Edit::Kind(EditKind::Retext), Some(7)), ("shape.set_text", json!({ "id": 7, "page": 3, "text": "salt" })));
    assert_eq!(command(Edit::Kind(EditKind::Delete), Some(7)), ("shape.delete", json!({ "ids": [7], "page": 3 })));
    assert_eq!(Edit::Shift(1.0, 1.0).word(), "move", "a move of the caller's own is a move");
    assert_eq!(Edit::Kind(EditKind::Add).word(), "add");
}

#[test]
fn the_target_of_an_edit_is_the_first_shape_of_the_first_page_that_has_one() {
    let mut session = Session::new();
    session.execute("file.new", &json!({})).unwrap();
    let doc = session.document().unwrap();
    assert_eq!(target(doc, Edit::Kind(EditKind::Cell)), None, "no shape, nothing to edit");
    let page = doc.pages.iter().next().unwrap().id;
    assert_eq!(target(doc, Edit::Kind(EditKind::Add)), Some((page, None)), "a new shape needs only a page");
    session.execute("shape.drop", &json!({ "master": "rectangle", "page": page, "x": 1.0, "y": 1.0 })).unwrap();
    session.execute("shape.drop", &json!({ "master": "ellipse", "page": page, "x": 3.0, "y": 1.0 })).unwrap();
    let doc = session.document().unwrap();
    let first = first_shape(doc).unwrap();
    assert_eq!(target(doc, Edit::Kind(EditKind::Delete)), Some((first.0, Some(first.1))));
    assert_eq!(target(doc, Edit::Kind(EditKind::Add)), Some((first.0, Some(first.1))), "a new shape goes to the page of the first shape");
}
