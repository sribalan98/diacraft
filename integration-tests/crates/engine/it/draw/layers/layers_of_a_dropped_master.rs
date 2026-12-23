//! **A shape dropped from the Document Stencil or from a stencil joins the layers its master shape lists** (`docs/commands/page.md`): the new shape, and each
//! member of a dropped group, writes its own list, because a list is not taken from the master. A shape whose formula
//! reads its own list follows the layers the drop puts it on.

use diacraft_doc::Owner;
use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use crate::draw::shapes::edit::{doc, drop_shape, id_of, num};
use crate::{blank_session, check_session, run};

fn list_of(s: &mut Session, page: u32, id: u32) -> String {
    run(s, "sheet.cell", json!({"page": page, "id": id, "cell": "LayerMember"}))["shown"].as_str().unwrap_or_default().to_owned()
}

/// The layers of page `page`, in the order of their numbers, each with how many shapes are on it.
fn layers_of(s: &mut Session, page: u32) -> Vec<(String, u64)> {
    let listed = run(s, "layer.list", json!({"page": page}));
    let one = |layer: &Json| (layer["name"].as_str().unwrap_or_default().to_owned(), layer["shapes"].as_u64().unwrap_or_default());
    listed["layers"].as_array().unwrap().iter().map(one).collect()
}

/// A rectangle of page 1 on the layer `name`.
fn rectangle_on(s: &mut Session, name: &str, x: f64) -> u32 {
    let shape = drop_shape(s, "rectangle", x, 3.0);
    run(s, "layer.add", json!({"page": 1, "name": name}));
    run(s, "layer.assign", json!({"page": 1, "ids": [shape], "layers": [name]}));
    shape
}

/// Makes the shape `shape` of page 1 the master `Pipe` of the stencil `stencil`.
fn made_master(s: &mut Session, stencil: &str, shape: u32) {
    run(s, "master.from_shapes", json!({"stencil": stencil, "page": 1, "shapes": [shape], "name": "Pipe"}));
}

/// Adds a page with no layers. → its id.
fn new_page(s: &mut Session) -> u32 {
    u32::try_from(run(s, "page.add", json!({}))["id"].as_u64().unwrap()).unwrap()
}

fn drop_pipe(s: &mut Session, stencil: &str, page: u32) -> Json {
    run(s, "shape.drop", json!({"stencil": stencil, "master": "Pipe", "page": page, "x": 2.0, "y": 2.0}))
}

#[test]
fn a_shape_dropped_from_the_document_stencil_joins_the_layer_its_master_lists() {
    let mut s = blank_session();
    let shape = rectangle_on(&mut s, "Pipes", 2.0);
    made_master(&mut s, "document", shape);
    let page = new_page(&mut s);
    let dropped = id_of(&drop_pipe(&mut s, "document", page));
    assert_eq!(list_of(&mut s, page, dropped), "0");
    assert_eq!(layers_of(&mut s, page), [("Pipes".to_owned(), 1)]);
    check_session(&s).unwrap();
}

#[test]
fn a_shape_dropped_from_a_stencil_joins_the_layer_its_master_lists() {
    let mut s = blank_session();
    let shape = rectangle_on(&mut s, "Pipes", 2.0);
    let stencil = run(&mut s, "stencil.new", json!({}))["id"].as_str().unwrap().to_owned();
    made_master(&mut s, &stencil, shape);
    let page = new_page(&mut s);
    let dropped = id_of(&drop_pipe(&mut s, &stencil, page));
    assert_eq!(list_of(&mut s, page, dropped), "0");
    assert_eq!(layers_of(&mut s, page), [("Pipes".to_owned(), 1)]);
    check_session(&s).unwrap();
}

#[test]
fn each_member_of_a_dropped_group_joins_the_layer_its_master_shape_lists() {
    let mut s = blank_session();
    let pipe = rectangle_on(&mut s, "Pipes", 2.0);
    let signal = rectangle_on(&mut s, "Signals", 4.0);
    let group = id_of(&run(&mut s, "shape.group", json!({"page": 1, "ids": [pipe, signal]})));
    made_master(&mut s, "document", group);
    let page = new_page(&mut s);
    let dropped = id_of(&drop_pipe(&mut s, "document", page));
    let group = doc(&s).find_shape(Owner::Page(page), dropped).unwrap();
    let members: Vec<u32> = doc(&s).shape(&group).unwrap().children.iter().map(|child| child.id).collect();
    let lists: Vec<String> = members.iter().map(|&id| list_of(&mut s, page, id)).collect();
    assert_eq!(lists, ["0", "1"]);
    assert_eq!(list_of(&mut s, page, dropped), "", "the group is on no layer, as its master shape is");
    assert_eq!(layers_of(&mut s, page), [("Pipes".to_owned(), 1), ("Signals".to_owned(), 1)]);
    check_session(&s).unwrap();
}

#[test]
fn a_locked_layer_takes_no_dropped_shape_and_the_drop_says_so() {
    let mut s = blank_session();
    let shape = rectangle_on(&mut s, "Pipes", 2.0);
    made_master(&mut s, "document", shape);
    run(&mut s, "layer.set", json!({"page": 1, "layer": "Pipes", "lock": true}));
    let answer = run(&mut s, "shape.drop", json!({"stencil": "document", "master": "Pipe", "page": 1, "x": 6.0, "y": 6.0}));
    let id = id_of(&answer);
    assert_eq!(list_of(&mut s, 1, id), "");
    let notes = answer["notes"].to_string();
    assert!(notes.contains("Pipes") && notes.contains("is locked"), "{answer}");
}

/// The master's width reads the shape's own list; the drop puts the new shape on the active layer, which its own list then names.
#[test]
fn a_dropped_shape_that_reads_its_layers_follows_the_active_layer_it_joins() {
    let mut s = blank_session();
    let shape = drop_shape(&mut s, "rectangle", 2.0, 3.0);
    run(&mut s, "sheet.set_cell", json!({"page": 1, "id": shape, "cell": "Width", "formula": "1+LEN(LayerMember)"}));
    made_master(&mut s, "document", shape);
    run(&mut s, "layer.add", json!({"page": 1, "name": "Now", "active": true}));
    let dropped = id_of(&drop_pipe(&mut s, "document", 1));
    assert_eq!(list_of(&mut s, 1, dropped), "0");
    assert!((num(doc(&s), dropped, "Width") - 2.0).abs() < 1.0e-9, "{}", num(doc(&s), dropped, "Width"));
    check_session(&s).unwrap();
}
