//! A shape let go over a group that accepts drops becomes its member: `shape.move`, `shape.drop` and
//! `shape.duplicate` take the group as `into_group`, and a call with none joins nothing. Numbers are paper inches on pages of the default scale.

use diacraft_doc::{CellAddr, CellEdit, Document, Owner, SheetRef, Value as CellValue, WriteOrigin};
use diacraft_engine::draw::group_drop::target_at;
use diacraft_engine::draw::shape_corners;
use diacraft_engine::{EngineError, Session};
use serde_json::json;

use crate::draw::protect::protect::{lock, set};
use crate::draw::shapes::edit::{doc, drop_shape, id_of};
use crate::{blank_session, check_session, run, snapshot};

type P = (f64, f64);

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1.0e-8
}

fn shape_of(d: &Document, id: u32) -> &diacraft_doc::Shape {
    d.shape(&d.find_shape(Owner::Page(1), id).unwrap_or_else(|| panic!("no shape {id}"))).unwrap()
}

fn top(d: &Document) -> Vec<u32> {
    d.page(1).unwrap().shapes.iter().map(|s| s.id).collect()
}

fn members(d: &Document, id: u32) -> Vec<u32> {
    shape_of(d, id).children.iter().map(|s| s.id).collect()
}

fn corners(d: &Document, id: u32) -> [P; 4] {
    shape_corners(d, 1, id).unwrap_or_else(|| panic!("no shape {id}"))
}

/// The box a shape's corners make: (left, bottom, right, top).
fn box_of(d: &Document, id: u32) -> (f64, f64, f64, f64) {
    let c = corners(d, id);
    let xs = c.iter().map(|p| p.0);
    let ys = c.iter().map(|p| p.1);
    (
        xs.clone().fold(f64::INFINITY, f64::min),
        ys.clone().fold(f64::INFINITY, f64::min),
        xs.fold(f64::NEG_INFINITY, f64::max),
        ys.fold(f64::NEG_INFINITY, f64::max),
    )
}

fn assert_box(what: &str, got: (f64, f64, f64, f64), want: (f64, f64, f64, f64)) {
    assert!(near(got.0, want.0) && near(got.1, want.1) && near(got.2, want.2) && near(got.3, want.3), "{what}: got {got:?}, want {want:?}");
}

/// A rectangle `w` by `h` inches with its pin at (`x`, `y`).
fn rect(s: &mut Session, x: f64, y: f64, w: f64, h: f64) -> u32 {
    let id = drop_shape(s, "rectangle", x, y);
    set(s, id, "Width", &format!("{w} in"));
    set(s, id, "Height", &format!("{h} in"));
    id
}

fn put(s: &mut Session, id: u32, name: &str, value: f64) {
    s.edit("test cell", |d| {
        let sheet = SheetRef::Shape(d.find_shape(Owner::Page(1), id).expect("the shape"));
        d.write_cell(&sheet, &CellAddr::direct(name), CellEdit::Value(CellValue::from_text(&value.to_string())), WriteOrigin::Drawing)
            .map(|_| ())
            .map_err(|e| EngineError::Internal { cmd: "test".into(), msg: e.to_string() })
    })
    .unwrap();
}

/// The drawing: the group G (1.5, 7.5) to (4.5, 8.5) that takes drops, and the 1 by 1 square S at (6, 5) that can be dropped.
fn drawing() -> (Session, u32, u32) {
    let mut s = blank_session();
    let a = rect(&mut s, 2.5, 8.0, 2.0, 1.0);
    let b = rect(&mut s, 3.5, 8.0, 2.0, 1.0);
    let g = id_of(&run(&mut s, "shape.group", json!({"ids": [a, b]})));
    run(&mut s, "shape.set_behavior", json!({"ids": [g], "takes_drops": true}));
    let sq = rect(&mut s, 6.0, 5.0, 1.0, 1.0);
    run(&mut s, "shape.set_behavior", json!({"ids": [sq], "joins_groups": true}));
    (s, g, sq)
}

/// Dragged by its middle to (3, 8), S becomes a member of G, drawn at (3, 8), G's box as it was, in one undo step that takes it back whole.
#[test]
fn a_shape_moved_over_a_group_that_takes_drops_joins_it_in_one_step() {
    let (mut s, g, sq) = drawing();
    let before = doc(&s).clone();
    let group_box = box_of(doc(&s), g);
    assert_box("the group", group_box, (1.5, 7.5, 4.5, 8.5));
    let steps = s.history().unwrap().undo_len();
    let answer = run(&mut s, "shape.move", json!({"ids": [sq], "dx": -3.0, "dy": 3.0, "into_group": g}));
    assert_eq!((answer["group"].as_u64(), answer["joined"].clone()), (Some(u64::from(g)), json!([sq])), "{answer}");
    let d = doc(&s);
    assert_eq!(members(d, g).last(), Some(&sq), "it is the group's front member");
    assert!(!top(d).contains(&sq), "it left the page's list");
    assert_box("the square is drawn where it was let go", box_of(d, sq), (2.5, 7.5, 3.5, 8.5));
    assert_box("the group's box is as it was", box_of(d, g), group_box);
    assert_eq!(check_session(&s), Ok(()));
    assert_eq!(s.history().unwrap().undo_len(), steps + 1, "the move and the joining are one step");
    assert_eq!(s.history().unwrap().next_undo_label(), Some("Move Object"), "named as the move is");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s), &before, "one Undo takes it back whole");
}

/// With either cell 0 the square stays on the page at (3, 8), and the answer says why; a group that is no target is no error.
#[test]
fn with_either_cell_clear_the_shape_only_moves() {
    let (mut s, g, sq) = drawing();
    run(&mut s, "shape.set_behavior", json!({"ids": [sq], "joins_groups": false}));
    let answer = run(&mut s, "shape.move", json!({"ids": [sq], "dx": -3.0, "dy": 3.0, "into_group": g}));
    assert!(answer.get("joined").is_none() && answer["notes"][0].as_str().unwrap().contains("IsDropSource"), "{answer}");
    assert!(top(doc(&s)).contains(&sq));
    assert_box("it moved", box_of(doc(&s), sq), (2.5, 7.5, 3.5, 8.5));

    let (mut s, g, sq) = drawing();
    run(&mut s, "shape.set_behavior", json!({"ids": [g], "takes_drops": false}));
    let answer = run(&mut s, "shape.move", json!({"ids": [sq], "dx": -3.0, "dy": 3.0, "into_group": g}));
    assert!(answer["notes"][0].as_str().unwrap().contains("IsDropTarget"), "{answer}");
    assert!(top(doc(&s)).contains(&sq) && members(doc(&s), g).len() == 2);
}

/// The pointer decides, and not the shape's box: let go at (4.6, 8), outside G's box, the square reaching over its edge, no group is the target.
#[test]
fn the_group_is_the_one_under_the_pointer_and_not_the_one_the_shape_reaches_over() {
    let (s, g, sq) = drawing();
    assert_eq!(target_at(doc(&s), 1, &[sq], (3.0, 8.0)), Some(g));
    assert_eq!(target_at(doc(&s), 1, &[sq], (1.5, 7.5)), Some(g), "a point on its edge is inside");
    assert_eq!(target_at(doc(&s), 1, &[sq], (4.6, 8.0)), None);
    assert_eq!(target_at(doc(&s), 1, &[sq], (3.0, 9.0)), None);
    assert_eq!(target_at(doc(&s), 1, &[g], (3.0, 8.0)), None, "a group is not dropped on itself");
    assert_eq!(target_at(doc(&s), 1, &[], (3.0, 8.0)), Some(g), "a master being dropped names no shape, and the group that takes drops is the one");
}

/// Nothing joins that cannot: no group that takes drops, no shape that may be dropped, a connector, a guide.
#[test]
fn only_a_group_that_takes_drops_is_a_target_for_a_shape_that_can_be_dropped() {
    let (mut s, g, sq) = drawing();
    run(&mut s, "shape.set_behavior", json!({"ids": [sq], "joins_groups": false}));
    assert_eq!(target_at(doc(&s), 1, &[sq], (3.0, 8.0)), None, "no shape dropped has IsDropSource 1");
    run(&mut s, "shape.set_behavior", json!({"ids": [sq], "joins_groups": true}));
    run(&mut s, "shape.set_behavior", json!({"ids": [g], "takes_drops": false}));
    assert_eq!(target_at(doc(&s), 1, &[sq], (3.0, 8.0)), None, "the group's IsDropTarget is 0");
    run(&mut s, "shape.set_behavior", json!({"ids": [g], "takes_drops": true}));
    let other = rect(&mut s, 8.0, 3.0, 1.0, 1.0);
    assert_eq!(target_at(doc(&s), 1, &[sq, other], (3.0, 8.0)), Some(g), "one that joins is enough");
    assert_eq!(target_at(doc(&s), 1, &[other], (3.0, 8.0)), None, "a shape that may not be dropped joins nothing");
    // A connector is never dropped into a group, whatever its cell reads.
    let c = id_of(&run(&mut s, "connector.add", json!({"from": {"id": sq}, "to": {"id": other}})));
    run(&mut s, "shape.set_behavior", json!({"ids": [c], "joins_groups": true}));
    assert_eq!(target_at(doc(&s), 1, &[c], (3.0, 8.0)), None);
}

/// The front one of several groups that take drops is meant, and a plain group in front of it is not looked at.
#[test]
fn of_several_groups_the_front_one_that_takes_drops_is_meant() {
    let (mut s, g, sq) = drawing();
    let a = rect(&mut s, 2.5, 8.0, 2.0, 1.0);
    let b = rect(&mut s, 3.5, 8.0, 2.0, 1.0);
    let front = id_of(&run(&mut s, "shape.group", json!({"ids": [a, b]})));
    assert_eq!(target_at(doc(&s), 1, &[sq], (3.0, 8.0)), Some(g), "a plain group in front is passed over");
    run(&mut s, "shape.set_behavior", json!({"ids": [front], "takes_drops": true}));
    assert_eq!(target_at(doc(&s), 1, &[sq], (3.0, 8.0)), Some(front), "the front one that takes drops");
    run(&mut s, "shape.order", json!({"ids": [g], "to": "front"}));
    assert_eq!(target_at(doc(&s), 1, &[sq], (3.0, 8.0)), Some(g));
}

/// `shape.move` by a program, a duplicate and a paste at that place join nothing, whatever the cells say; with `into_group` the move joins the shape.
#[test]
fn a_program_a_duplicate_and_a_paste_join_nothing_and_into_group_does() {
    let (mut s, g, sq) = drawing();
    run(&mut s, "shape.move", json!({"ids": [sq], "dx": -3.0, "dy": 3.0}));
    assert!(top(doc(&s)).contains(&sq) && members(doc(&s), g).len() == 2, "a move of a program joins nothing");
    let copy = run(&mut s, "shape.duplicate", json!({"ids": [sq], "dx": 0.0, "dy": 0.0}));
    let copy = u32::try_from(copy["ids"][0].as_u64().unwrap()).unwrap();
    assert!(top(doc(&s)).contains(&copy) && members(doc(&s), g).len() == 2, "a duplicate joins nothing");
    run(&mut s, "edit.copy", json!({"ids": [sq]}));
    let pasted = run(&mut s, "edit.paste", json!({"x": 3.0, "y": 8.0}));
    let pasted = u32::try_from(pasted["ids"][0].as_u64().unwrap()).unwrap();
    assert!(top(doc(&s)).contains(&pasted) && members(doc(&s), g).len() == 2, "a paste joins nothing");
    // The same shape, moved with into_group: the result.
    let (mut s, g, sq) = drawing();
    run(&mut s, "shape.move", json!({"ids": [sq], "dx": -3.0, "dy": 3.0, "into_group": g}));
    assert_eq!(members(doc(&s), g).last(), Some(&sq));
}

/// A shape that cannot join the group named says why in `notes`; a pool, which a rule makes, as well as a rectangle.
#[test]
fn a_pool_that_does_not_join_the_group_named_says_why() {
    for (stencil, master) in [("basic", "rectangle"), ("bpmn", "bpmn.pool")] {
        let (mut s, g, _) = drawing();
        run(&mut s, "shape.set_behavior", json!({"ids": [g], "takes_drops": false}));
        let answer = run(&mut s, "shape.drop", json!({"stencil": stencil, "master": master, "page": 1, "x": 3.0, "y": 8.0, "into_group": g}));
        let made = u32::try_from(answer["id"].as_u64().unwrap()).unwrap();
        let joined = members(doc(&s), g).contains(&made);
        assert!(joined || answer["notes"].as_array().is_some_and(|notes| !notes.is_empty()), "{master} did not join and nothing says so: {answer}");
    }
}

/// A member dragged out of its group stays a member, and the group's box reaches it.
#[test]
fn a_member_moved_out_of_its_group_stays_a_member_and_the_group_is_fitted() {
    let (mut s, g, sq) = drawing();
    run(&mut s, "shape.move", json!({"ids": [sq], "dx": -3.0, "dy": 3.0, "into_group": g}));
    run(&mut s, "shape.move", json!({"ids": [sq], "dx": 5.0, "dy": -3.0}));
    let d = doc(&s);
    assert_eq!(members(d, g).last(), Some(&sq), "still a member");
    assert_box("the square is where it was let go", box_of(d, sq), (7.5, 4.5, 8.5, 5.5));
    let group = box_of(d, g);
    assert!(group.2 >= 8.5 - 1.0e-8 && group.1 <= 4.5 + 1.0e-8, "the group's box reaches it: {group:?}");
}

/// With several shapes dragged, those with IsDropSource 1 join, in their drawing order, and the others only move.
#[test]
fn of_several_shapes_dragged_those_that_can_be_dropped_join_in_their_drawing_order() {
    let (mut s, g, sq) = drawing();
    let plain = rect(&mut s, 8.0, 5.0, 1.0, 1.0);
    let second = rect(&mut s, 6.0, 3.0, 1.0, 1.0);
    run(&mut s, "shape.set_behavior", json!({"ids": [second], "joins_groups": true}));
    run(&mut s, "shape.move", json!({"ids": [second, plain, sq], "dx": -3.0, "dy": 3.0, "into_group": g}));
    let d = doc(&s);
    assert_eq!(&members(d, g)[2..], [sq, second], "in their drawing order: the square is below the other");
    assert!(top(d).contains(&plain), "the one that may not be dropped only moved");
}

/// A shape on a locked layer or a group with `LockGroup` only moves, and the answer says why (what Add to Group refuses is refused here too).
#[test]
fn what_add_to_group_refuses_is_refused_and_the_shape_only_moves() {
    let (mut s, g, sq) = drawing();
    lock(&mut s, g, "LockGroup", "1");
    let answer = run(&mut s, "shape.move", json!({"ids": [sq], "dx": -3.0, "dy": 3.0, "into_group": g}));
    assert!(answer.get("joined").is_none(), "{answer}");
    assert!(answer["notes"].as_array().is_some_and(|n| !n.is_empty()), "the words say why: {answer}");
    assert!(top(doc(&s)).contains(&sq));
    assert_box("it moved", box_of(doc(&s), sq), (2.5, 7.5, 3.5, 8.5));
}

/// A master dropped from a stencil joins as a dragged shape does when its master says IsDropSource 1, and lands on the page when it does not.
#[test]
fn a_master_dropped_over_a_group_joins_when_its_cell_says_so() {
    let (mut s, g, sq) = drawing();
    // A master of the square, which holds the cell.
    let made = run(&mut s, "master.from_shapes", json!({"stencil": "document", "page": 1, "shapes": [sq], "name": "Joiner"}));
    let master = made["name"].clone();
    assert_eq!(master, json!("Joiner"));
    let steps = s.history().unwrap().undo_len();
    let dropped = run(&mut s, "shape.drop", json!({"master": master, "stencil": "document", "page": 1, "x": 3.0, "y": 8.0, "into_group": g}));
    let id = id_of(&dropped);
    assert!(members(doc(&s), g).contains(&id), "{dropped}");
    assert_eq!(dropped["group"], json!(g));
    assert_eq!(s.history().unwrap().undo_len(), steps + 1);
    assert_eq!(s.history().unwrap().next_undo_label(), Some("Drop On Page"));
    // A built-in master holds no IsDropSource: it lands on the page, and says why.
    let plain = run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 8.0, "into_group": g}));
    let plain = id_of(&plain);
    assert!(top(doc(&s)).contains(&plain) && !members(doc(&s), g).contains(&plain));
    // Without into_group it joins nothing even where the cell says so.
    let again = id_of(&run(&mut s, "shape.drop", json!({"master": master, "stencil": "document", "page": 1, "x": 3.0, "y": 8.0})));
    assert!(top(doc(&s)).contains(&again));
}

/// A group in front of a container at the place takes the shape, and a container in front of the group takes it.
#[test]
fn a_group_in_front_of_a_container_takes_the_shape_and_one_behind_does_not() {
    let (mut s, g, sq) = drawing();
    // A container round two shapes that stand either side of the group holds the group's place too.
    let (m1, m2) = (rect(&mut s, 1.0, 11.0, 1.0, 1.0), rect(&mut s, 7.0, 6.0, 1.0, 1.0));
    let container = id_of(&run(&mut s, "container.add", json!({"ids": [m1, m2]})));
    run(&mut s, "shape.order", json!({"ids": [container], "to": "back"}));
    assert_eq!(target_at(doc(&s), 1, &[sq], (3.0, 8.0)), Some(g), "the group is in front of the container");
    run(&mut s, "shape.order", json!({"ids": [container], "to": "front"}));
    assert_eq!(target_at(doc(&s), 1, &[sq], (3.0, 8.0)), None, "the container is in front of the group");
}

/// A copy dragged with Ctrl joins as the original would: `shape.duplicate` takes the group too.
#[test]
fn a_copy_dragged_over_a_group_joins_it_when_the_window_names_the_group() {
    let (mut s, g, sq) = drawing();
    let answer = run(&mut s, "shape.duplicate", json!({"ids": [sq], "dx": -3.0, "dy": 3.0, "into_group": g}));
    let copy = u32::try_from(answer["ids"][0].as_u64().unwrap()).unwrap();
    assert_eq!((answer["group"].as_u64(), answer["joined"].clone()), (Some(u64::from(g)), json!([copy])), "{answer}");
    assert!(top(doc(&s)).contains(&sq), "the original stays on the page");
    assert_eq!(members(doc(&s), g).last(), Some(&copy));
}

/// A cell no group holds reads as the root style does: a plain group takes nothing. The defaults change no drawing: a drop, a paste and a program's move on a plain group join nothing.
#[test]
fn a_plain_group_takes_no_drop_and_a_plain_shape_is_no_drop() {
    let mut s = blank_session();
    let a = rect(&mut s, 2.5, 8.0, 2.0, 1.0);
    let b = rect(&mut s, 3.5, 8.0, 2.0, 1.0);
    let g = id_of(&run(&mut s, "shape.group", json!({"ids": [a, b]})));
    let sq = rect(&mut s, 6.0, 5.0, 1.0, 1.0);
    assert_eq!(target_at(doc(&s), 1, &[sq], (3.0, 8.0)), None);
    run(&mut s, "shape.move", json!({"ids": [sq], "dx": -3.0, "dy": 3.0, "into_group": g}));
    assert!(top(doc(&s)).contains(&sq) && members(doc(&s), g).len() == 2);
    put(&mut s, sq, "IsDropSource", 1.0);
    run(&mut s, "shape.move", json!({"ids": [sq], "dx": 0.5, "dy": 0.0, "into_group": g}));
    assert!(top(doc(&s)).contains(&sq), "the group does not accept drops");
}

/// A shape on a locked layer is not edited; `shape.add_to_group` is refused for a `group` on one, `cmd/shape/locked.rs`. Catches `into_group` naming a group on a locked layer:
/// the registry reads `id`, `ids` and `group`, not `into_group`, and the group's own check reads only its members' layers, so the square joins the locked group (its members and box change).
#[test]
fn a_shape_moved_over_a_group_on_a_locked_layer_does_not_join_it() {
    let (mut s, g, sq) = drawing();
    run(&mut s, "layer.add", json!({"name": "Frozen"}));
    run(&mut s, "layer.assign", json!({"ids": [g], "layers": ["Frozen"]}));
    run(&mut s, "layer.set", json!({"layer": "Frozen", "lock": true}));
    assert!(s.execute("shape.add_to_group", &json!({"group": g, "ids": [sq]})).is_err(), "Add to Group refuses the locked group");
    let _ = s.execute("shape.move", &json!({"ids": [sq], "dx": -3.0, "dy": 3.0, "into_group": g}));
    assert_eq!(members(doc(&s), g).len(), 2, "the group on the locked layer keeps its members");
    assert!(top(doc(&s)).contains(&sq), "the square stays on the page");
}

/// A shape dropped with `into_group` naming a group on a locked layer is refused, and nothing changes.
#[test]
fn a_shape_dropped_over_a_group_on_a_locked_layer_does_not_join_it() {
    let (mut s, g, _) = drawing();
    run(&mut s, "layer.add", json!({"name": "Frozen"}));
    run(&mut s, "layer.assign", json!({"ids": [g], "layers": ["Frozen"]}));
    run(&mut s, "layer.set", json!({"layer": "Frozen", "lock": true}));
    let before = snapshot(&s);
    let r = s.execute("shape.drop", &json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 8.0, "into_group": g}));
    assert!(r.is_err(), "the group is on a locked layer: {r:?}");
    assert_eq!(snapshot(&s).document, before.document, "nothing changed");
}

/// A copy made with `into_group` naming a group on a locked layer is refused, and nothing changes.
#[test]
fn a_copy_duplicated_over_a_group_on_a_locked_layer_does_not_join_it() {
    let (mut s, g, sq) = drawing();
    run(&mut s, "layer.add", json!({"name": "Frozen"}));
    run(&mut s, "layer.assign", json!({"ids": [g], "layers": ["Frozen"]}));
    run(&mut s, "layer.set", json!({"layer": "Frozen", "lock": true}));
    let before = snapshot(&s);
    let r = s.execute("shape.duplicate", &json!({"ids": [sq], "dx": -3.0, "dy": 3.0, "into_group": g}));
    assert!(r.is_err(), "the group is on a locked layer: {r:?}");
    assert_eq!(snapshot(&s).document, before.document, "nothing changed");
}
