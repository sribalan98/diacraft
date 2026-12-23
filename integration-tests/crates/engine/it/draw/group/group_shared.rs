//! What the members of two instances of a group master have alike is held once, in a drawing made by drops and in one opened from a file, and an edit of one instance is of that one.
//!
//! The instances are Tasks of the BPMN stencil: twelve shapes with the geometry of every mark a Task can show, the hidden ones too.

use std::sync::Arc;

use diacraft_doc::{Document, Section, Shape};
use diacraft_engine::Session;
use diacraft_sheetxml::model::held_bytes_of;
use serde_json::json;

use crate::draw::group::group_geometry::{local_dump, shape_of};
use crate::draw::shapes::edit::{doc, drop_shape};
use crate::support::native_common::{Dir, opened, pinned};
use crate::{blank_session, run};

const TASK: &str = "bpmn.task";

/// As many Tasks as the drawings hold whose bytes are counted.
const MANY: u32 = 300;

/// Drops `count` Tasks, each in a place of its own. → their `ID`s.
fn drop_tasks(s: &mut Session, count: u32) -> Vec<u32> {
    (0..count).map(|at| drop_shape(s, TASK, f64::from(at % 20) * 1.5, f64::from(at / 20) * 1.25)).collect()
}

fn held(d: &Document) -> u64 {
    held_bytes_of([d], u64::MAX)
}

/// The `Geometry` sections of `shape` and of every shape in it, each member's in their order.
fn geometry(shape: &Shape) -> Vec<Arc<Section>> {
    let own = shape.sheet.sections.iter().filter(|section| section.name.as_str() == "Geometry").cloned();
    own.chain(shape.children.iter().flat_map(|member| geometry(member))).collect()
}

/// How many of the `Geometry` sections of the instance `other` are held by the instance `one` too, and how many it has. Two members of one Task have an equal section as well, so a section is
/// looked for in every member of `one`.
fn alike(d: &Document, one: u32, other: u32) -> (usize, usize) {
    let (one, other) = (geometry(shape_of(d, one)), geometry(shape_of(d, other)));
    assert_eq!(one.len(), other.len());
    (other.iter().filter(|section| one.iter().any(|held| Arc::ptr_eq(held, section))).count(), other.len())
}

/// What each member of `id` holds of geometry, as text.
fn members(d: &Document, id: u32) -> Vec<(u32, Vec<String>)> {
    shape_of(d, id).children.iter().map(|member| (member.id, local_dump(d, member.id))).collect()
}

/// The bound is the figure of the `.diacraft` and a tenth. Measured: 4,004,852 bytes dropped and 3,989,433 opened, where each Task held its own geometry 137,767,884 dropped.
#[test]
fn many_tasks_dropped_hold_what_the_drawing_holds_when_a_diacraft_of_it_is_opened() {
    let mut s = pinned();
    drop_tasks(&mut s, MANY);
    let dir = Dir::new();
    let path = dir.path("tasks.diacraft");
    run(&mut s, "file.save_as", json!({"path": path}));
    let (dropped, read) = (held(doc(&s)), held(doc(&opened(&path))));
    assert!(dropped <= read / 10 * 11, "{MANY} Tasks dropped hold {dropped} bytes, and {read} opened from a .diacraft");
}

/// The bound is the figure of the `.diacraft` and a tenth. Measured: 3,984,127 bytes opened from the `.vsdx` and 3,989,433 from the `.diacraft`.
#[test]
fn many_tasks_opened_from_a_vsdx_hold_what_they_hold_opened_from_a_diacraft() {
    let mut s = pinned();
    drop_tasks(&mut s, MANY);
    let dir = Dir::new();
    let [vsdx, native] = ["tasks.vsdx", "tasks.diacraft"].map(|name| {
        let path = dir.path(name);
        run(&mut s, "file.save_as", json!({"path": path}));
        held(doc(&opened(&path)))
    });
    assert!(vsdx <= native / 10 * 11, "{MANY} Tasks opened from a .vsdx hold {vsdx} bytes, and {native} opened from a .diacraft");
}

#[test]
fn an_instance_holds_the_geometry_of_the_one_of_its_master_before_it() {
    let mut s = blank_session();
    let first = drop_shape(&mut s, TASK, 2.0, 2.0);
    let other = drop_shape(&mut s, "bpmn.gateway", 4.0, 2.0);
    let second = drop_shape(&mut s, TASK, 6.0, 2.0);
    let d = doc(&s);
    let (same, all) = alike(d, first, second);
    assert!(all > 0 && same == all, "{same} of {all} sections of the second Task are the first one's");
    assert_ne!(shape_of(d, first).master, shape_of(d, other).master);
    // Every member is a shape of its own, whatever it holds.
    let ids = |id: u32| shape_of(d, id).children.iter().map(|member| member.id).collect::<Vec<_>>();
    assert!(ids(first).iter().all(|id| !ids(second).contains(id)));
}

#[test]
fn an_edit_of_a_members_geometry_is_of_its_instance_alone_with_undo_and_redo() {
    let mut s = blank_session();
    let tasks = drop_tasks(&mut s, 3);
    let state = |s: &Session| tasks.iter().map(|id| members(doc(s), *id)).collect::<Vec<_>>();
    let before = state(&s);
    let of = before[1].iter().position(|(_, dump)| !dump.is_empty()).expect("a member with geometry");
    run(&mut s, "sheet.set_cell", json!({"page": 1, "id": before[1][of].0, "cell": "Geometry1.X1", "formula": "Width*0.25"}));
    let after = state(&s);
    assert_eq!((&after[0], &after[2]), (&before[0], &before[2]), "the instances before it and after it");
    let changed: Vec<usize> = (0..before[1].len()).filter(|at| after[1][*at] != before[1][*at]).collect();
    assert_eq!(changed, [of], "one member of its own");
    let (same, all) = alike(doc(&s), tasks[0], tasks[2]);
    assert_eq!(same, all, "the others still hold one geometry");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(state(&s), before);
    run(&mut s, "edit.redo", json!({}));
    assert_eq!(state(&s), after);
}

#[test]
fn a_mark_shown_by_one_instance_is_shown_by_it_alone() {
    let mut s = blank_session();
    let tasks = drop_tasks(&mut s, 3);
    let state = |s: &Session| tasks.iter().map(|id| members(doc(s), *id)).collect::<Vec<_>>();
    let before = state(&s);
    run(&mut s, "sheet.set_cell", json!({"page": 1, "id": tasks[1], "cell": "Prop.BpmnTaskType.Value", "formula": "\"Service\""}));
    let after = state(&s);
    assert_ne!(after[1], before[1]);
    assert_eq!((&after[0], &after[2]), (&before[0], &before[2]));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(state(&s), before);
}
