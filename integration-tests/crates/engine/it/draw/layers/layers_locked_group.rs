//! **A group on a locked layer keeps its pin and size** (in `docs/commands/shapes.md`): an edit of a member
//! on no locked layer goes through, and the group is not fitted to its members. An edit that would take the group away with its last member is refused in words.

use diacraft_engine::Session;
use serde_json::json;

use crate::draw::shapes::edit::{doc, drop_shape, id_of, num};
use crate::{blank_session, check_session, run, snapshot};

/// The pin, the width and the height of shape `id` of page 1, as they are now.
fn frame(s: &Session, id: u32) -> [f64; 4] {
    ["PinX", "PinY", "Width", "Height"].map(|cell| num(doc(s), id, cell))
}

/// Adds the layer `name` and puts the shape `id` alone on it (not its members, which stay on no layer).
fn put_on(s: &mut Session, id: u32, name: &str) {
    run(s, "layer.add", json!({"name": name}));
    run(s, "layer.assign", json!({"ids": [id], "layers": [name]}));
}

fn lock(s: &mut Session, name: &str) {
    run(s, "layer.set", json!({"layer": name, "lock": true}));
}

/// Two rectangles `m1` and `m2` on no layer in a group `g`, which is on the locked layer `L`. → the session and `[m1, m2, g]`.
fn locked_group() -> (Session, [u32; 3]) {
    let mut s = blank_session();
    let [m1, m2] = [(2.0, 3.0), (4.0, 3.0)].map(|(x, y)| drop_shape(&mut s, "rectangle", x, y));
    let g = id_of(&run(&mut s, "shape.group", json!({"ids": [m1, m2]})));
    put_on(&mut s, g, "L");
    lock(&mut s, "L");
    (s, [m1, m2, g])
}

#[test]
fn a_member_moved_sized_or_deleted_leaves_a_group_on_a_locked_layer_its_pin_and_size() {
    let (mut s, [m1, m2, g]) = locked_group();
    let was = frame(&s, g);
    let pin = num(doc(&s), m1, "PinX");
    run(&mut s, "shape.move", json!({"ids": [m1], "dx": 3.0, "dy": 0.0}));
    assert_eq!(frame(&s, g), was, "after a move of a member");
    assert!((num(doc(&s), m1, "PinX") - pin - 3.0).abs() < 1.0e-6, "the member moved");
    run(&mut s, "shape.resize", json!({"id": m1, "x": 1.0, "y": 1.0, "width": 2.0, "height": 2.5}));
    assert_eq!(frame(&s, g), was, "after a resize of a member");
    assert!((num(doc(&s), m1, "Height") - 2.5).abs() < 1.0e-6, "the member was sized");
    run(&mut s, "shape.delete", json!({"ids": [m2]}));
    assert!(doc(&s).find_shape(diacraft_doc::Owner::Page(1), m2).is_none(), "the member was deleted");
    assert_eq!(frame(&s, g), was, "after a delete of a member");
    check_session(&s).unwrap();
}

#[test]
fn a_group_on_a_locked_layer_and_an_unlocked_one_is_not_fitted_to_its_members() {
    let mut s = blank_session();
    let [m1, m2] = [(2.0, 3.0), (4.0, 3.0)].map(|(x, y)| drop_shape(&mut s, "rectangle", x, y));
    let g = id_of(&run(&mut s, "shape.group", json!({"ids": [m1, m2]})));
    run(&mut s, "layer.add", json!({"name": "Held"}));
    run(&mut s, "layer.add", json!({"name": "Open"}));
    run(&mut s, "layer.assign", json!({"ids": [g], "layers": ["Open", "Held"]}));
    lock(&mut s, "Held");
    let was = frame(&s, g);
    run(&mut s, "shape.move", json!({"ids": [m1], "dx": 3.0, "dy": 0.0}));
    assert_eq!(frame(&s, g), was);
}

/// `inner` is a group of two rectangles on no layer, `outer` a group of `inner` and a third rectangle. → the session and `[m1, third, inner, outer]`; the group `locked`
/// (`inner` or `outer`) is put on the layer `L`, which is locked.
fn nested(lock_outer: bool) -> (Session, [u32; 4]) {
    let mut s = blank_session();
    let [m1, m2, third] = [(2.0, 3.0), (4.0, 3.0), (8.0, 3.0)].map(|(x, y)| drop_shape(&mut s, "rectangle", x, y));
    let inner = id_of(&run(&mut s, "shape.group", json!({"ids": [m1, m2]})));
    if !lock_outer {
        put_on(&mut s, inner, "L");
    }
    let outer = id_of(&run(&mut s, "shape.group", json!({"ids": [inner, third]})));
    if lock_outer {
        put_on(&mut s, outer, "L");
    }
    lock(&mut s, "L");
    (s, [m1, third, inner, outer])
}

#[test]
fn a_group_inside_a_locked_group_is_fitted_by_its_own_layers_and_the_locked_group_is_not() {
    let (mut s, [m1, _, inner, outer]) = nested(true);
    let (inner_was, outer_was) = (frame(&s, inner), frame(&s, outer));
    run(&mut s, "shape.move", json!({"ids": [m1], "dx": -1.0, "dy": 0.0}));
    assert!(
        (frame(&s, inner)[2] - inner_was[2] - 1.0).abs() < 1.0e-6,
        "the group inside, on no layer, is the box of its members again: {:?}",
        frame(&s, inner)
    );
    assert_eq!(frame(&s, outer), outer_was, "the locked group keeps its pin and size");
    check_session(&s).unwrap();
}

#[test]
fn a_locked_group_inside_another_keeps_its_pin_and_size_while_the_outer_one_is_fitted() {
    let (mut s, [m1, third, inner, outer]) = nested(false);
    let (inner_was, outer_was) = (frame(&s, inner), frame(&s, outer));
    run(&mut s, "shape.move", json!({"ids": [m1], "dx": -1.0, "dy": 0.0}));
    assert_eq!(frame(&s, inner), inner_was, "the locked group inside");
    assert_eq!(frame(&s, outer), outer_was, "the outer group's box is the box of the groups in it, which did not change");
    run(&mut s, "shape.move", json!({"ids": [third], "dx": 1.0, "dy": 0.0}));
    assert!((frame(&s, outer)[2] - outer_was[2] - 1.0).abs() < 1.0e-6, "the outer group is fitted: {:?}", frame(&s, outer));
    assert_eq!(frame(&s, inner), inner_was);
}

#[test]
fn taking_the_last_member_out_of_a_group_on_a_locked_layer_is_refused_in_words() {
    let (mut s, [m1, m2, g]) = locked_group();
    let before = snapshot(&s);
    let e = s.execute("shape.remove_from_group", &json!({"ids": [m1, m2]})).expect_err("the locked group went with its members");
    let words = e.to_string();
    for part in [format!("group {g} is on layer 0 (\"L\"), which is locked"), "would delete the group".to_owned()] {
        assert!(words.contains(&part), "{words}");
    }
    assert_eq!(snapshot(&s), before, "nothing changed");
    // One of two goes out, and the group keeps its pin and size; the one left is the last.
    let was = frame(&s, g);
    run(&mut s, "shape.remove_from_group", json!({"ids": [m1]}));
    assert_eq!(frame(&s, g), was);
    let before = snapshot(&s);
    let e = s.execute("shape.remove_from_group", &json!({"ids": [m2]})).expect_err("the locked group went with its last member");
    assert!(e.to_string().contains(&format!("group {g} is on layer")), "{e}");
    assert_eq!(snapshot(&s), before);
    run(&mut s, "layer.set", json!({"layer": "L", "lock": false}));
    let out = run(&mut s, "shape.remove_from_group", json!({"ids": [m2]}));
    assert_eq!(out["deleted"], json!([g]), "unlocked, the group goes with its last member");
}

/// The group stays, empty, as after a delete or a cut of the last member of any group, and keeps its pin and size.
#[test]
fn deleting_or_cutting_the_last_member_leaves_the_empty_group_on_a_locked_layer_as_it_was() {
    for command in ["shape.delete", "edit.cut"] {
        let (mut s, [m1, m2, g]) = locked_group();
        let was = frame(&s, g);
        run(&mut s, command, json!({"ids": [m1, m2]}));
        let group = doc(&s).find_shape(diacraft_doc::Owner::Page(1), g).and_then(|at| doc(&s).shape(&at)).expect("the group stays");
        assert!(group.children.is_empty(), "{command}");
        assert_eq!(frame(&s, g), was, "{command}");
        check_session(&s).unwrap();
    }
}

/// Group on one member takes it out of its group first, so for the only member of a locked group it is refused as Remove from Group is.
#[test]
fn grouping_the_only_member_of_a_group_on_a_locked_layer_by_itself_is_refused_in_words() {
    let mut s = blank_session();
    let m = drop_shape(&mut s, "rectangle", 2.0, 3.0);
    let g = id_of(&run(&mut s, "shape.group", json!({"ids": [m]})));
    put_on(&mut s, g, "L");
    lock(&mut s, "L");
    let before = snapshot(&s);
    let e = s.execute("shape.group", &json!({"ids": [m]})).expect_err("the locked group went with its only member");
    assert!(e.to_string().contains(&format!("group {g} is on layer 0 (\"L\"), which is locked")), "{e}");
    assert_eq!(snapshot(&s), before, "nothing changed");
}
