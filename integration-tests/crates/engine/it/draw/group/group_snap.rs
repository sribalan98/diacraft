//! The members of a group as snap targets: with `IsSnapTarget` 1, a cell no group holds reading 1, the dynamic grid pulls a shape moved near a
//! member to the member's edge; with 0 the group is one box and only its box pulls. Numbers are paper inches on pages of the default scale.

use diacraft_doc::{CellAddr, CellName, Owner, Resolver, SheetRef};
use diacraft_engine::Session;
use serde_json::json;

use crate::draw::protect::protect::{box_at, set};
use crate::draw::shapes::edit::{doc, id_of};
use crate::{blank_session, run};

/// The page's x of the middle of shape `id`.
fn pin_x(s: &Session, id: u32) -> f64 {
    let d = doc(s);
    let sheet = SheetRef::Shape(d.find_shape(Owner::Page(1), id).unwrap());
    Resolver::new(d).resolve(&sheet, &CellAddr::direct("PinX")).and_then(|f| f.value.cell?.value.as_ref()?.number()).unwrap()
}

/// A group of two rectangles 2 by 1, A over x 2 to 4 and B over x 6 to 8, y 4.5 to 5.5, and a narrow rectangle S, 0.4 by 1, above them with its middle at (5, 9). Only the alignment
/// to the edges and middles of other shapes pulls.
fn drawing() -> (Session, u32, u32, u32) {
    let mut s = blank_session();
    run(&mut s, "snap.set", json!({"grid": false, "ruler": false, "alignment_box": true}));
    let a = box_at(&mut s, 3.0, 5.0);
    let b = box_at(&mut s, 7.0, 5.0);
    let g = id_of(&run(&mut s, "shape.group", json!({"ids": [a, b]})));
    let narrow = box_at(&mut s, 5.0, 9.0);
    set(&mut s, narrow, "Width", "0.4 in");
    (s, g, b, narrow)
}

/// A box lines up by its left edge with the left edges of other shapes, its middle with their middles and its right edge with their right edges. S moved right by 1.18 has its left
/// edge 0.02 short of the left edge of B (x = 6), and with the members as targets the alignment puts it on that edge: its middle at 6.2.
#[test]
fn a_shape_moved_near_a_member_is_pulled_to_the_members_edge() {
    let (mut s, _, _, narrow) = drawing();
    let said = run(&mut s, "shape.move", json!({"ids": [narrow], "dx": 1.18, "dy": 0.0, "snap": true}));
    assert!((pin_x(&s, narrow) - 6.2).abs() < 1e-6, "pulled to B's left edge: {}; the move said {said}", pin_x(&s, narrow));
}

/// With the group's `IsSnapTarget` 0 the group is one box, whose edges and middle are 2, 5 and 8: nothing near S pulls it.
#[test]
fn a_group_that_reads_zero_is_one_box_and_its_members_pull_nothing() {
    let (mut s, g, _, narrow) = drawing();
    run(&mut s, "shape.set_behavior", json!({"ids": [g], "snap_to_members": false}));
    run(&mut s, "shape.move", json!({"ids": [narrow], "dx": 1.18, "dy": 0.0, "snap": true}));
    assert!((pin_x(&s, narrow) - 6.18).abs() < 1e-6, "left where it was put: {}", pin_x(&s, narrow));
}

/// A member dragged is pulled by its brothers and not by its own group, whose box is made of it; the group dragged is pulled by nothing of its own.
#[test]
fn a_shape_is_not_pulled_by_what_moves_with_it() {
    let (mut s, g, _, narrow) = drawing();
    let before = pin_x(&s, g);
    // S out of the way, and the group moved by 0.03 to the right: its own members are no targets for it, so the move is as asked.
    run(&mut s, "shape.move", json!({"ids": [narrow], "dx": -4.5, "dy": 0.0}));
    run(&mut s, "shape.move", json!({"ids": [g], "dx": 0.03, "dy": 0.0, "snap": true}));
    assert!((pin_x(&s, g) - (before + 0.03)).abs() < 1e-6, "the group is not pulled to its own members: {} from {before}", pin_x(&s, g));
}

/// What the shape a drop made is, if it is a group: how many members it holds and whether it, or its master's shape, writes an `IsSnapTarget` cell.
fn group_of_drop(d: &diacraft_doc::Document, made: &serde_json::Value) -> Option<(usize, bool)> {
    let id = u32::try_from(made["id"].as_u64()?).ok()?;
    let shape = d.shape(&d.find_shape(Owner::Page(1), id)?)?;
    if shape.children.is_empty() {
        return None;
    }
    let name = CellName::new("IsSnapTarget");
    let in_master = shape
        .master
        .and_then(|m| d.master(m))
        .and_then(|m| m.shapes.iter().find(|x| Some(x.id) == shape.master_shape))
        .is_some_and(|x| x.sheet.cells.contains_key(&name));
    Some((shape.children.len(), shape.sheet.cells.contains_key(&name) || in_master))
}

/// Not a test of anything: how many masters of the built-in stencils, every one opened, are groups, and how many of those write an `IsSnapTarget` of their own, for the people who
/// decide whether the members that are drawn parts (the rings of a BPMN event, the icons of a network shape) should be targets. Run with `--run-ignored only` and `--no-capture`.
#[test]
#[ignore = "counts the group masters of the built-in stencils and prints the count"]
fn a_count_of_the_group_masters_whose_members_become_targets() {
    let mut s = blank_session();
    let first = run(&mut s, "stencil.list", json!({}));
    let wanted: Vec<String> = first["available"].as_array().unwrap().iter().filter_map(|e| e["id"].as_str().map(str::to_owned)).collect();
    for id in &wanted {
        let _ = s.execute("stencil.open", &json!({"id": id}));
    }
    let listing = run(&mut s, "stencil.list", json!({}));
    let (mut total, mut stencils, mut groups, mut writing) = (0usize, 0usize, Vec::<String>::new(), 0usize);
    for stencil in listing["stencils"].as_array().unwrap() {
        stencils += 1;
        let stencil_id = stencil["id"].as_str().unwrap().to_owned();
        for master in stencil["masters"].as_array().unwrap() {
            total += 1;
            let key = master["id"].clone();
            let Ok(made) = s.execute("shape.drop", &json!({"master": key, "stencil": stencil_id, "page": 1, "x": 5.0, "y": 5.0})) else { continue };
            if let Some((members, own)) = group_of_drop(doc(&s), &made) {
                writing += usize::from(own);
                groups.push(format!(
                    "{stencil_id}/{}: {members} members{}",
                    master["name"].as_str().unwrap_or("?"),
                    if own { ", writes IsSnapTarget" } else { "" }
                ));
            }
            let _ = s.execute("edit.undo", &json!({}));
        }
    }
    println!(
        "GROUP MASTERS: {} of {total} masters in {stencils} built-in stencils are groups, {writing} of them write an IsSnapTarget cell",
        groups.len()
    );
    for line in &groups {
        println!("GROUP MASTER {line}");
    }
}
