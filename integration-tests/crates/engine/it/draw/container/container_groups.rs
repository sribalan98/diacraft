//! Containers and groups (`docs/commands/containers.md`): a group stands in the container its
//! shapes stood in, a container goes into a group with what it holds, the ties inside a group rest, and no tie names a shape that is gone. Each drawing is
//! undone to what it was, and saved and opened again in the three formats with the same ties.

use std::collections::BTreeMap;

use diacraft_doc::{Document, ShapeList};
use diacraft_engine::Session;
use diacraft_engine::draw::shape_corners;
use serde_json::{Value as Json, json};

use crate::draw::container::classifier_lists::dropped;
use crate::draw::container::container::{add_container, members, order, ties, two_in_a_container};
use crate::draw::container::swimlane::{codes, made};
use crate::draw::group::group::{assert_same_picture, render};
use crate::draw::shapes::edit::{doc, drop_shape, id_of};
use crate::support::odg_build::Dir;
use crate::{Snapshot, blank_session, check_session, run, snapshot};

// ---- helpers ------------------------------------------------------------------------------------------------------------------------------------------------

/// The `ID` of every shape of page 1, those in groups too, each group before what it holds.
fn every_shape(d: &Document) -> Vec<u32> {
    fn walk(list: &ShapeList, out: &mut Vec<u32>) {
        for shape in list.iter().filter(|shape| !shape.del) {
            out.push(shape.id);
            walk(&shape.children, out);
        }
    }
    let mut out = Vec::new();
    walk(&d.page(1).unwrap().shapes, &mut out);
    out
}

/// The ties of every shape of page 1 that has some, by `ID`.
fn every_tie(d: &Document) -> BTreeMap<u32, String> {
    every_shape(d).into_iter().map(|id| (id, ties(d, id))).filter(|(_, text)| !text.is_empty()).collect()
}

/// The members of the group `id`, in drawing order.
fn inside(d: &Document, id: u32) -> Vec<u32> {
    let at = d.find_shape(diacraft_doc::Owner::Page(1), id).unwrap();
    d.shape(&at).unwrap().children.iter().map(|shape| shape.id).collect()
}

/// Every tie of the page names a shape that is there, and a tie of a container or a list is written on both sides.
fn assert_ties_are_whole(d: &Document, what: &str) {
    let ids = every_shape(d);
    let all: BTreeMap<u32, BTreeMap<u32, Vec<u32>>> = ids.iter().map(|id| (*id, codes(d, *id))).collect();
    for (id, held) in &all {
        for (code, named) in held {
            for other in named {
                assert!(all.contains_key(other), "{what}: shape {id} names shape {other}, which is gone: {held:?}");
                let back = match code {
                    1 => vec![4],
                    2 => vec![5],
                    3 => vec![6],
                    4 => vec![1],
                    5 => vec![2],
                    6 => vec![3],
                    _ => continue,
                };
                let names_back = back.iter().any(|code| all[other].get(code).is_some_and(|ids| ids.contains(id)));
                assert!(names_back, "{what}: shape {id} names shape {other} under {code}, and not the other way: {:?}", all[other]);
            }
        }
    }
}

/// The steps since `before` are undone one by one to the very drawing, and done again; and each format holds the ties the drawing has.
fn assert_undone_and_saved(s: &mut Session, before: &Snapshot, what: &str) {
    let now = s.document().cloned();
    let steps = snapshot(s).undo_steps - before.undo_steps;
    for _ in 0..steps {
        run(s, "edit.undo", json!({}));
    }
    assert!(s.document().cloned() == before.document, "{what}: the drawing after {steps} undos is not the one there was");
    for _ in 0..steps {
        run(s, "edit.redo", json!({}));
    }
    assert!(s.document().cloned() == now, "{what}: the drawing after {steps} redos is not the one there was");
    let want = every_tie(doc(s));
    for ext in ["vsdx", "odg", "diacraft"] {
        let dir = Dir::new();
        let path = dir.path(&format!("drawing.{ext}"));
        run(s, "file.save_as", json!({ "path": path }));
        let mut back = Session::isolated();
        run(&mut back, "file.open", json!({ "path": path }));
        assert_eq!(every_tie(doc(&back)), want, "{what}: the ties in the .{ext} file");
    }
    assert_eq!(check_session(s), Ok(()), "{what}");
}

fn group_of(s: &mut Session, ids: &[u32]) -> u32 {
    id_of(&run(s, "shape.group", json!({ "ids": ids })))
}

fn ungroup(s: &mut Session, id: u32) -> Json {
    run(s, "shape.ungroup", json!({"ids": [id]}))
}

/// The bottom left corner of each shape, on the page.
fn corners(s: &Session, ids: &[u32]) -> Vec<(f64, f64)> {
    ids.iter().map(|id| shape_corners(doc(s), 1, *id).unwrap()[0]).collect()
}

/// How far each of `ids` has come from `was`, all the same to a millionth of an inch: → the way.
fn way(s: &Session, ids: &[u32], was: &[(f64, f64)], what: &str) -> (f64, f64) {
    let now = corners(s, ids);
    let ways: Vec<(f64, f64)> = now.iter().zip(was).map(|(now, was)| (now.0 - was.0, now.1 - was.1)).collect();
    let first = ways[0];
    assert!(ways.iter().all(|by| (by.0 - first.0).abs() < 1.0e-6 && (by.1 - first.1).abs() < 1.0e-6), "{what}: the shapes {ids:?} went by {ways:?}");
    first
}

fn error_of(s: &mut Session, id: &str, params: &Json) -> String {
    s.execute(id, params).expect_err("the command is refused").to_string()
}

/// A container round three squares. → (session, the squares, the container)
fn three_in_a_container() -> (Session, [u32; 3], u32) {
    let mut s = blank_session();
    let squares = [2.0, 4.0, 6.0].map(|x| drop_shape(&mut s, "rectangle", x, 4.0));
    let c = add_container(&mut s, json!({"ids": squares, "heading": "Stage"}));
    assert_eq!(members(&mut s, c), squares);
    (s, squares, c)
}

// ---- a group in the place of members ------------------------------------------------------------------------------------------------------------------------

#[test]
fn a_group_of_members_takes_their_place_in_the_container_and_gives_it_back_when_it_is_taken_apart() {
    let (mut s, [a, b, other], c) = three_in_a_container();
    let before = snapshot(&s);
    let was = every_tie(doc(&s));
    let group = group_of(&mut s, &[a, b]);
    assert_eq!(members(&mut s, c), [group, other], "the group stands where its shapes stood");
    assert_eq!(codes(doc(&s), group), BTreeMap::from([(4, vec![c])]));
    assert!(codes(doc(&s), a).is_empty() && codes(doc(&s), b).is_empty(), "the shapes in the group are named no more");
    assert_ties_are_whole(doc(&s), "grouped");
    assert_undone_and_saved(&mut s, &before, "grouped");
    let selected = run(&mut s, "container.select_contents", json!({"ids": [c]}));
    let selected: Vec<u32> = selected["ids"].as_array().unwrap().iter().map(|id| u32::try_from(id.as_u64().unwrap()).unwrap()).collect();
    assert_eq!(selected, [group, other], "Select Contents");
    // Apart again: the shapes are members both ways, in the order they had.
    let grouped = snapshot(&s);
    ungroup(&mut s, group);
    assert_eq!(members(&mut s, c), [a, b, other]);
    assert_eq!(every_tie(doc(&s)), was);
    assert_undone_and_saved(&mut s, &grouped, "taken apart");
}

#[test]
fn a_container_with_a_group_among_its_members_is_deleted_with_all_of_it() {
    let (mut s, [a, b, _], c) = three_in_a_container();
    group_of(&mut s, &[a, b]);
    let before = snapshot(&s);
    run(&mut s, "shape.delete", json!({"ids": [c]}));
    assert!(every_shape(doc(&s)).is_empty(), "{:?} stay", every_shape(doc(&s)));
    assert_undone_and_saved(&mut s, &before, "deleted");
}

#[test]
fn a_group_put_into_a_container_is_its_member_and_its_shapes_are_members_once_it_is_taken_apart() {
    let mut s = blank_session();
    let c = add_container(&mut s, json!({"x": 4.0, "y": 4.0, "width": 6.0, "height": 5.0, "heading": "Stage"}));
    let (a, b) = (drop_shape(&mut s, "rectangle", 12.0, 4.0), drop_shape(&mut s, "ellipse", 14.0, 4.0));
    let group = group_of(&mut s, &[a, b]);
    run(&mut s, "shape.move", json!({"ids": [group], "dx": -9.0, "dy": 0.0}));
    assert_eq!(members(&mut s, c), [group], "dropped into the container");
    assert!(ties(doc(&s), a).is_empty() && ties(doc(&s), b).is_empty(), "its shapes are not named");
    let before = snapshot(&s);
    ungroup(&mut s, group);
    assert_eq!(members(&mut s, c), [a, b]);
    assert_ties_are_whole(doc(&s), "taken apart");
    assert_undone_and_saved(&mut s, &before, "taken apart");
}

#[test]
fn a_member_added_to_a_group_outside_leaves_its_container_and_one_added_to_a_group_inside_stays_in_it() {
    let (mut s, [a, b, other], c) = three_in_a_container();
    let outside = [12.0, 14.0].map(|x| drop_shape(&mut s, "ellipse", x, 4.0));
    let group = group_of(&mut s, &outside);
    let before = snapshot(&s);
    run(&mut s, "shape.add_to_group", json!({"group": group, "ids": [a]}));
    assert_eq!(members(&mut s, c), [b, other]);
    assert!(ties(doc(&s), a).is_empty() && ties(doc(&s), group).is_empty());
    assert_ties_are_whole(doc(&s), "added to a group outside");
    assert_undone_and_saved(&mut s, &before, "added to a group outside");
    // A group that is a member itself takes another member: the container holds the group alone.
    let held = group_of(&mut s, &[b]);
    let before = snapshot(&s);
    run(&mut s, "shape.add_to_group", json!({"group": held, "ids": [other]}));
    assert_eq!(members(&mut s, c), [held]);
    assert_ties_are_whole(doc(&s), "added to a group inside");
    assert_undone_and_saved(&mut s, &before, "added to a group inside");
}

#[test]
fn a_group_of_members_of_two_containers_stands_in_the_innermost_that_held_them_all() {
    for nested in [true, false] {
        let what = format!("nested {nested}");
        let mut s = blank_session();
        let squares = [2.0, 5.0, 8.0].map(|x| drop_shape(&mut s, "rectangle", x, 4.0));
        let first = add_container(&mut s, json!({"ids": [squares[0]], "heading": "First"}));
        let second = add_container(&mut s, json!({"ids": [squares[1]], "heading": "Second"}));
        let round = nested.then(|| add_container(&mut s, json!({"ids": [first, second, squares[2]], "heading": "Round"})));
        let before = snapshot(&s);
        let group = group_of(&mut s, &squares[..2]);
        assert!(members(&mut s, first).is_empty() && members(&mut s, second).is_empty(), "{what}: neither holds a shape");
        match round {
            Some(round) => {
                let mut held = members(&mut s, round);
                held.sort_unstable();
                assert_eq!(held, [squares[2], first, second, group], "{what}");
            }
            None => assert!(ties(doc(&s), group).is_empty(), "{what}: no container held both"),
        }
        assert_ties_are_whole(doc(&s), &what);
        assert_undone_and_saved(&mut s, &before, &what);
    }
}

// ---- a container in a group ---------------------------------------------------------------------------------------------------------------------------------

/// A drawing that has containers or lists, and what a person names of it to group.
fn drawings() -> Vec<(&'static str, Session, Vec<u32>)> {
    let mut all = Vec::new();
    let mut s = blank_session();
    let classes = [2.0, 6.0].map(|x| dropped(&mut s, "uml-class.class", x, 6.0));
    all.push(("two classes", s, classes.to_vec()));
    let (mut s, a, b, c) = two_in_a_container();
    let line = id_of(&run(&mut s, "connector.add", json!({"from": {"id": a}, "to": {"id": b}})));
    if !members(&mut s, c).contains(&line) {
        run(&mut s, "container.add_member", json!({"ids": [line], "container": c}));
    }
    all.push(("a container with two shapes and a line", s, vec![c]));
    let mut s = blank_session();
    let entity = dropped(&mut s, "crows-foot.entity", 4.0, 5.0);
    all.push(("an entity", s, vec![entity]));
    let (s, r) = made("horizontal");
    all.push(("a cross-functional flowchart", s, vec![u32::try_from(r["frame"].as_u64().unwrap()).unwrap()]));
    all
}

#[test]
fn a_container_goes_into_a_group_with_what_it_holds_and_comes_out_as_it_was() {
    for (what, mut s, named) in drawings() {
        let before = snapshot(&s);
        let (shapes, was, picture) = (order(doc(&s)), every_tie(doc(&s)), render(&s));
        let places = corners(&s, &shapes);
        assert!(shapes.len() > named.len(), "{what}: the fixture holds shapes");
        let group = group_of(&mut s, &named);
        assert_eq!(order(doc(&s)), [group], "{what}: everything went into the group");
        assert_eq!(inside(doc(&s), group), shapes, "{what}: in the order it had on the page");
        assert_eq!(every_tie(doc(&s)), was, "{what}: the ties between the shapes of the group stay");
        assert_same_picture(&s, &picture, what);
        assert_undone_and_saved(&mut s, &before, what);
        run(&mut s, "shape.move", json!({"ids": [group], "dx": 0.0, "dy": 1.0}));
        let by = way(&s, &shapes, &places, what);
        assert!(by.0.abs() < 1.0e-6 && (by.1 - 1.0).abs() < 1.0e-6, "{what}: moved by {by:?}");
        run(&mut s, "shape.move", json!({"ids": [group], "dx": 0.0, "dy": -1.0}));
        let grouped = snapshot(&s);
        ungroup(&mut s, group);
        assert_eq!(order(doc(&s)), shapes, "{what}: every shape in its place");
        assert_eq!(every_tie(doc(&s)), was, "{what}: every member in its order");
        way(&s, &shapes, &places, what);
        assert_same_picture(&s, &picture, what);
        assert_undone_and_saved(&mut s, &grouped, what);
    }
}

#[test]
fn a_copy_of_a_group_with_a_container_has_ties_of_its_own() {
    for (what, mut s, named) in drawings() {
        let group = group_of(&mut s, &named);
        let (first, was) = (every_shape(doc(&s)), every_tie(doc(&s)));
        run(&mut s, "edit.copy", json!({"ids": [group]}));
        run(&mut s, "edit.paste", json!({}));
        let d = doc(&s);
        assert_ties_are_whole(d, what);
        let copied: Vec<u32> = every_shape(d).into_iter().filter(|id| !first.contains(id)).collect();
        assert_eq!(copied.len(), first.len(), "{what}");
        let tied = copied.iter().filter(|id| !ties(d, **id).is_empty()).count();
        assert_eq!(tied, was.len(), "{what}: as many shapes of the copy have ties");
        let names_the_first = copied.iter().flat_map(|id| codes(d, *id).into_values().flatten()).any(|id| first.contains(&id));
        assert!(!names_the_first, "{what}: the copy names the shapes it was made of");
    }
}

#[test]
fn a_container_moved_alone_in_its_group_leaves_its_member_and_carries_it_again_once_it_is_out() {
    let (mut s, a, b, c) = two_in_a_container();
    let group = group_of(&mut s, &[c]);
    let was = corners(&s, &[a, b]);
    run(&mut s, "shape.move", json!({"ids": [c], "dx": 0.5, "dy": 0.25}));
    let by = way(&s, &[a, b], &was, "the ties rest in the group");
    assert!(by.0.abs() < 1.0e-6 && by.1.abs() < 1.0e-6, "the members of the container went by {by:?}");
    assert_eq!(codes(doc(&s), c)[&1], [a, b], "and they are its members still");
    ungroup(&mut s, group);
    assert_eq!(members(&mut s, c), [a, b]);
    run(&mut s, "shape.move", json!({"ids": [c], "dx": 0.5, "dy": 0.25}));
    let by = way(&s, &[a, b], &was, "out of the group");
    assert!((by.0 - 0.5).abs() < 1.0e-6 && (by.1 - 0.25).abs() < 1.0e-6, "the members of the container went by {by:?}");
}

#[test]
fn a_shape_named_with_the_container_that_holds_it_counts_once_and_a_container_in_a_container_goes_along() {
    let mut s = blank_session();
    let squares = [3.0, 6.0].map(|x| drop_shape(&mut s, "rectangle", x, 4.0));
    let inner = add_container(&mut s, json!({"ids": [squares[0]], "heading": "Inner"}));
    let round = add_container(&mut s, json!({"ids": [inner, squares[1]], "heading": "Round"}));
    let held = add_container(&mut s, json!({"ids": [round], "heading": "Outside"}));
    let (shapes, was) = (order(doc(&s)), every_tie(doc(&s)));
    let before = snapshot(&s);
    let group = group_of(&mut s, &[round, inner, squares[0], round]);
    let along: Vec<u32> = shapes.iter().copied().filter(|id| *id != held).collect();
    assert_eq!(inside(doc(&s), group), along);
    assert_eq!(members(&mut s, held), [group], "the tie of the outermost to the container outside goes to the group");
    assert_ties_are_whole(doc(&s), "nested");
    assert_undone_and_saved(&mut s, &before, "nested");
    ungroup(&mut s, group);
    assert_eq!((order(doc(&s)), every_tie(doc(&s))), (shapes, was));
}

#[test]
fn a_container_added_to_a_group_goes_in_with_what_it_holds_and_comes_out_with_it() {
    let (mut s, a, b, c) = two_in_a_container();
    let outside = [12.0, 14.0].map(|x| drop_shape(&mut s, "ellipse", x, 4.0));
    let group = group_of(&mut s, &outside);
    let was = every_tie(doc(&s));
    let before = snapshot(&s);
    run(&mut s, "shape.add_to_group", json!({"group": group, "ids": [c]}));
    assert_eq!(order(doc(&s)), [group]);
    assert_eq!(every_tie(doc(&s)), was);
    assert_undone_and_saved(&mut s, &before, "added");
    let added = snapshot(&s);
    run(&mut s, "shape.remove_from_group", json!({"ids": [c]}));
    let mut out = order(doc(&s));
    out.sort_unstable();
    assert_eq!(out, [a, b, c, group], "the container comes out with its members");
    assert_eq!(members(&mut s, c), [a, b]);
    assert_eq!(every_tie(doc(&s)), was);
    assert_undone_and_saved(&mut s, &added, "removed");
}

#[test]
fn a_member_removed_from_a_group_without_its_container_leaves_the_container() {
    let (mut s, a, b, c) = two_in_a_container();
    let group = group_of(&mut s, &[c]);
    let before = snapshot(&s);
    run(&mut s, "shape.remove_from_group", json!({"ids": [a]}));
    assert_eq!(inside(doc(&s), group).len(), 2);
    assert_eq!(codes(doc(&s), c), BTreeMap::from([(1, vec![b])]));
    assert!(ties(doc(&s), a).is_empty());
    assert_ties_are_whole(doc(&s), "removed");
    assert_undone_and_saved(&mut s, &before, "removed");
}

// ---- what a lock holds --------------------------------------------------------------------------------------------------------------------------------------

#[test]
fn a_locked_container_goes_into_a_group_whole_and_its_member_group_is_not_taken_apart() {
    let (mut s, [a, b, _], c) = three_in_a_container();
    let inner = group_of(&mut s, &[a, b]);
    run(&mut s, "container.lock", json!({"ids": [c], "locked": true}));
    let before = snapshot(&s);
    for (command, params) in [
        ("shape.ungroup", json!({"ids": [inner]})),
        ("shape.remove_from_group", json!({"ids": [a, b]})),
        ("shape.group", json!({"ids": [inner]})),
        ("shape.union", json!({"ids": [inner]})),
    ] {
        let why = error_of(&mut s, command, &params);
        assert_eq!(snapshot(&s), before, "{command} is refused and changes nothing: {why}");
    }
    let why = error_of(&mut s, "shape.ungroup", &json!({"ids": [inner]}));
    assert!(why.contains(&format!("shape {inner}")) && why.contains(&format!("{c}")) && why.contains("locked"), "{why}");
    // Named itself, the container loses nothing.
    let was = every_tie(doc(&s));
    let group = group_of(&mut s, &[c]);
    assert_eq!(every_tie(doc(&s)), was);
    ungroup(&mut s, group);
    assert_eq!(every_tie(doc(&s)), was);
}

#[test]
fn a_frame_inside_a_locked_container_is_not_disbanded() {
    let (mut s, a, _, inner) = two_in_a_container();
    let c = add_container(&mut s, json!({"ids": [inner], "heading": "Round"}));
    run(&mut s, "container.lock", json!({"ids": [c], "locked": true}));
    let before = snapshot(&s);
    let why = error_of(&mut s, "container.disband", &json!({"ids": [inner]}));
    assert!(why.contains(&format!("shape {inner}")) && why.contains("locked"), "{why}");
    assert_eq!(snapshot(&s), before);
    assert!(members(&mut s, inner).contains(&a));
}

#[test]
fn a_member_on_a_locked_layer_keeps_its_container_out_of_a_group() {
    let (mut s, a, _, c) = two_in_a_container();
    run(&mut s, "layer.add", json!({"name": "Held"}));
    run(&mut s, "layer.assign", json!({"ids": [a], "layers": ["Held"]}));
    run(&mut s, "layer.set", json!({"layer": "Held", "lock": true}));
    let before = snapshot(&s);
    let why = error_of(&mut s, "shape.group", &json!({"ids": [c]}));
    assert!(why.contains(&format!("shape {a}")) && why.contains("Held"), "{why}");
    assert_eq!(snapshot(&s), before);
}

// ---- shapes that are gone ------------------------------------------------------------------------------------------------------------------------------------

#[test]
fn no_tie_names_a_shape_that_an_operation_a_layer_or_a_group_took_away() {
    for command in ["shape.union", "shape.fragment", "shape.subtract", "layer.delete", "shape.ungroup", "shape.remove_from_group"] {
        let mut s = blank_session();
        let a = drop_shape(&mut s, "rectangle", 3.5, 5.0);
        let b = drop_shape(&mut s, "rectangle", 4.0, 5.0);
        let round = if command.contains("group") { group_of(&mut s, &[a, b]) } else { a };
        let named = if round == a { vec![a, b] } else { vec![round] };
        let c = add_container(&mut s, json!({"ids": named, "heading": "Stage"}));
        let callout = id_of(&run(&mut s, "callout.insert", json!({"ids": [round]})));
        assert_eq!(codes(doc(&s), callout)[&6], [round], "{command}: the fixture");
        run(&mut s, "layer.add", json!({"name": "Draft"}));
        run(&mut s, "layer.assign", json!({"ids": named, "layers": ["Draft"]}));
        let before = snapshot(&s);
        let params = match command {
            "layer.delete" => json!({"layer": "Draft", "shapes": "delete"}),
            "shape.ungroup" => json!({"ids": [round]}),
            _ => json!({"ids": [a, b]}),
        };
        run(&mut s, command, params);
        // Subtract keeps its first shape and takes the others.
        let went = if command == "shape.subtract" { b } else { round };
        assert!(!every_shape(doc(&s)).contains(&went), "{command}: shape {went} went");
        assert!(every_shape(doc(&s)).contains(&c));
        assert_ties_are_whole(doc(&s), command);
        assert_undone_and_saved(&mut s, &before, command);
    }
}
