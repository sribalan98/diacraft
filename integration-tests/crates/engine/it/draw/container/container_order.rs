//! The drawing order of a container and what it holds (`docs/commands/shapes.md`): Bring to Front and Bring Forward take the contents along, so that a
//! filled container does not cover them, and Send to Back and Send Backward move the shape named alone.

use diacraft_doc::{CellAddr, CellEdit, Document, Owner, SheetRef, Value as Cell, WriteOrigin};
use diacraft_engine::{EngineError, Session};
use serde_json::{Value as Json, json};

use crate::draw::container::classifier_lists::{dropped, items};
use crate::draw::container::container::{add_container, members, order};
use crate::draw::container::swimlane::{codes, ids, made};
use crate::draw::shapeops::shapeops::assert_unchanged;
use crate::draw::shapes::edit::{doc, drop_shape, id_of};
use crate::{blank_session, run, snapshot};

// ---- helpers ------------------------------------------------------------------------------------------------------------------------------------------------

fn reorder(s: &mut Session, id: u32, to: &str) -> Json {
    run(s, "shape.order", json!({"ids": [id], "to": to}))
}

/// The members of the group `id`, in drawing order.
fn inside(d: &Document, id: u32) -> Vec<u32> {
    let at = d.find_shape(Owner::Page(1), id).unwrap();
    d.shape(&at).unwrap().children.iter().map(|shape| shape.id).collect()
}

/// Puts shape `id` of page 1 in the band `level`: a new shape holds no `DisplayLevel`, and no command writes one.
fn in_band(s: &mut Session, id: u32, level: &str) {
    s.edit("test: a band", |d| {
        let sheet = SheetRef::Shape(d.find_shape(Owner::Page(1), id).unwrap());
        d.write_cell(&sheet, &CellAddr::direct("DisplayLevel"), CellEdit::Value(Cell::from_text(level)), WriteOrigin::Drawing)
            .map(|_| ())
            .map_err(|e| EngineError::Internal { cmd: "test".into(), msg: e.to_string() })
    })
    .unwrap();
}

/// A square in a container, and a square beside them that was drawn last. → (session, the member, the container, the other square)
fn one_in_a_container() -> (Session, u32, u32, u32) {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "rectangle", 3.0, 4.0);
    let c = add_container(&mut s, json!({"ids": [a]}));
    let free = drop_shape(&mut s, "rectangle", 7.5, 9.0);
    assert_eq!(members(&mut s, c), [a]);
    assert_eq!(order(doc(&s)), [c, a, free]);
    (s, a, c, free)
}

// ---- to the front with the contents -------------------------------------------------------------------------------------------------------------------------

#[test]
fn a_container_goes_to_the_front_with_its_member_on_it_as_one_step() {
    let (mut s, a, c, free) = one_in_a_container();
    let before = snapshot(&s);
    let answer = reorder(&mut s, c, "front");
    assert_eq!(order(doc(&s)), [free, c, a], "the member is still in front of its container");
    assert_eq!(answer["moved"], 2, "{answer}");
    let after = snapshot(&s);
    assert_eq!(after.undo_steps, before.undo_steps + 1);
    assert_eq!(s.history().unwrap().next_undo_label(), Some("Bring to Front"));
    run(&mut s, "edit.undo", json!({}));
    assert!(s.document().cloned() == before.document, "one Undo brings the order back");
    run(&mut s, "edit.redo", json!({}));
    // At the front already: nothing to do, and no step.
    let before = snapshot(&s);
    assert_eq!(reorder(&mut s, c, "front")["moved"], 0);
    assert_unchanged(&s, &before, "a container and its member that are in front already");
}

#[test]
fn a_container_goes_forward_one_place_with_its_member() {
    let (mut s, a, c, free) = one_in_a_container();
    let last = drop_shape(&mut s, "rectangle", 1.0, 9.0);
    assert_eq!(reorder(&mut s, c, "forward")["moved"], 2);
    assert_eq!(order(doc(&s)), [free, c, a, last]);
    assert_eq!(s.history().unwrap().next_undo_label(), Some("Bring forward"));
    assert_eq!(reorder(&mut s, c, "forward")["moved"], 2);
    assert_eq!(order(doc(&s)), [free, last, c, a]);
}

/// A container, its member, and a free shape that lies over the member but is none of its members. The reference application leaves the member at the back, behind the free shape and the container.
#[test]
fn a_free_shape_over_a_member_ends_behind_the_container_and_its_member() {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "rectangle", 3.0, 4.0);
    let c = add_container(&mut s, json!({"ids": [a]}));
    let over = drop_shape(&mut s, "ellipse", 7.5, 9.0);
    run(&mut s, "container.lock", json!({"ids": [c], "locked": true}));
    run(&mut s, "shape.place", json!({"ids": [over], "x": 3.25, "y": 4.0}));
    assert_eq!(members(&mut s, c), [a], "the free shape is no member");
    assert_eq!(order(doc(&s)), [c, a, over]);
    reorder(&mut s, c, "front");
    assert_eq!(order(doc(&s)), [over, c, a]);
}

#[test]
fn a_uml_class_goes_to_the_front_and_forward_with_its_rows() {
    let mut s = blank_session();
    let class = dropped(&mut s, "uml-class.class", 4.0, 5.0);
    let rows = items(&mut s, class);
    assert_eq!(rows.len(), 3, "{rows:?}");
    let was = order(doc(&s));
    let one = drop_shape(&mut s, "rectangle", 1.0, 1.0);
    let two = drop_shape(&mut s, "rectangle", 7.0, 1.0);
    assert_eq!(reorder(&mut s, class, "forward")["moved"], 4);
    assert_eq!(order(doc(&s)), [&[one], was.as_slice(), &[two]].concat(), "forward");
    assert_eq!(reorder(&mut s, class, "front")["moved"], 4);
    assert_eq!(order(doc(&s)), [&[one, two], was.as_slice()].concat(), "to the front");
    // A row named alone goes alone.
    reorder(&mut s, rows[0], "back");
    assert_eq!(order(doc(&s))[0], rows[0]);
}

#[test]
fn a_list_goes_to_the_front_with_its_lanes_and_the_shapes_in_them() {
    let (mut s, flowchart) = made("horizontal");
    let (list, lanes) = (u32::try_from(flowchart["lane_list"].as_u64().unwrap()).unwrap(), ids(&flowchart["lanes"]));
    let in_a_lane = drop_shape(&mut s, "rectangle", 1.0, 1.0);
    run(&mut s, "container.add_member", json!({"container": lanes[0], "ids": [in_a_lane]}));
    let free = drop_shape(&mut s, "rectangle", 1.0, 10.5);
    let before = order(doc(&s));
    let going: Vec<u32> = before.iter().copied().filter(|id| *id == list || lanes.contains(id) || *id == in_a_lane).collect();
    assert_eq!(going.len(), 2 + lanes.len(), "the list, its lanes and the shape: {before:?}");
    let stay: Vec<u32> = before.iter().copied().filter(|id| !going.contains(id)).collect();
    assert_eq!(stay.last(), Some(&free), "a shape stands in front of them");
    reorder(&mut s, list, "front");
    assert_eq!(order(doc(&s)), [stay, going].concat());
}

#[test]
fn a_nested_container_goes_to_the_front_with_what_it_holds() {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "rectangle", 3.0, 4.0);
    let inner = add_container(&mut s, json!({"ids": [a]}));
    let b = drop_shape(&mut s, "rectangle", 6.0, 4.0);
    let outer = add_container(&mut s, json!({"ids": [inner, b]}));
    let free = drop_shape(&mut s, "rectangle", 1.0, 10.0);
    let before = order(doc(&s));
    assert_eq!(before.last(), Some(&free));
    let contents: Vec<u32> = before.iter().copied().filter(|id| *id != free).collect();
    assert_eq!(reorder(&mut s, outer, "front")["moved"], 4);
    assert_eq!(order(doc(&s)), [&[free], contents.as_slice()].concat(), "the outer one, the inner one and both squares, in the order they had");
    // The inner one alone goes over the other square, and its own square goes with it.
    reorder(&mut s, inner, "front");
    let now = order(doc(&s));
    assert_eq!(now[now.len() - 2..], [inner, a], "{now:?}");
    assert_eq!(codes(doc(&s), inner).get(&4), Some(&vec![outer]), "the ties stay");
}

// ---- what stays ---------------------------------------------------------------------------------------------------------------------------------------------

#[test]
fn a_member_and_a_container_sent_back_go_alone() {
    let (mut s, a, c, free) = one_in_a_container();
    assert_eq!(reorder(&mut s, a, "back")["moved"], 1);
    assert_eq!(order(doc(&s)), [a, c, free], "the member is behind its container");
    assert_eq!(members(&mut s, c), [a]);
    // The container after its member again, and a shape at the very back: the container goes behind it, and the member stays in sight.
    reorder(&mut s, c, "back");
    assert_eq!(order(doc(&s)), [c, a, free]);
    reorder(&mut s, free, "back");
    assert_eq!(order(doc(&s)), [free, c, a]);
    assert_eq!(reorder(&mut s, c, "backward")["moved"], 1);
    assert_eq!(order(doc(&s)), [c, free, a]);
    // A member brought to the front goes alone too.
    reorder(&mut s, free, "front");
    assert_eq!(reorder(&mut s, a, "front")["moved"], 1);
    assert_eq!(order(doc(&s)), [c, free, a]);
}

#[test]
fn a_container_in_a_group_takes_the_contents_that_are_in_the_group_with_it() {
    let (mut s, a, c, free) = one_in_a_container();
    let group = id_of(&run(&mut s, "shape.group", json!({"ids": [c, free]})));
    let last = drop_shape(&mut s, "rectangle", 1.0, 1.0);
    assert_eq!(inside(doc(&s), group), [c, a, free]);
    assert_eq!(reorder(&mut s, c, "front")["moved"], 2);
    assert_eq!(inside(doc(&s), group), [free, c, a]);
    assert_eq!(order(doc(&s)), [group, last], "the page's own order stays");
}

/// A file may hold a tie from a container of the page to a member of a group. The member stays in its group's order.
#[test]
fn a_shape_in_another_group_is_not_reordered_with_the_container_that_names_it() {
    let (mut s, a, c, free) = one_in_a_container();
    let b = drop_shape(&mut s, "rectangle", 1.0, 1.0);
    let d = drop_shape(&mut s, "rectangle", 2.5, 1.0);
    let group = id_of(&run(&mut s, "shape.group", json!({"ids": [b, d]})));
    let formula = format!("SUM(DEPENDSON(1,Sheet.{a}!SheetRef(),Sheet.{b}!SheetRef()))");
    run(&mut s, "sheet.set_cell", json!({"id": c, "page": 1, "cell": "Relationships", "formula": formula}));
    assert_eq!(codes(doc(&s), c).get(&1), Some(&vec![a, b]));
    reorder(&mut s, c, "front");
    assert_eq!(order(doc(&s)), [free, group, c, a]);
    assert_eq!(inside(doc(&s), group), [b, d]);
}

/// The bands of `DisplayLevel` hold for the contents as for the shapes named: a member of a lower band ends in front of its own band, behind the container.
#[test]
fn the_contents_keep_to_their_own_band() {
    let (mut s, a, c, free) = one_in_a_container();
    let low = drop_shape(&mut s, "rectangle", 1.0, 1.0);
    for id in [a, low] {
        in_band(&mut s, id, "-100");
    }
    for id in [low, a] {
        reorder(&mut s, id, "back");
    }
    assert_eq!(order(doc(&s)), [a, low, c, free]);
    reorder(&mut s, c, "front");
    assert_eq!(order(doc(&s)), [low, a, free, c]);
}

/// A shape on a locked layer is not reordered, and so the container that would take it along is not brought to the front. Sent back it goes alone.
#[test]
fn a_member_on_a_locked_layer_keeps_its_container_from_the_front() {
    let (mut s, a, c, free) = one_in_a_container();
    run(&mut s, "layer.add", json!({"name": "Held"}));
    run(&mut s, "layer.assign", json!({"ids": [a], "layers": ["Held"]}));
    run(&mut s, "layer.set", json!({"layer": "Held", "lock": true}));
    let before = snapshot(&s);
    for to in ["front", "forward"] {
        let words = s.execute("shape.order", &json!({"ids": [c], "to": to})).expect_err("the member is locked").to_string();
        assert!(words.contains(&format!("shape {a} is on layer")) && words.contains("reordered"), "{words}");
        assert_unchanged(&s, &before, to);
    }
    reorder(&mut s, free, "back");
    reorder(&mut s, c, "back");
    assert_eq!(order(doc(&s)), [c, free, a]);
}
