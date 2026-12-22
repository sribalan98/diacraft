//! The master window, through `Session::execute` as the control channel, the CLI and MCP call the commands: `master.edit`, `master.close`, `master.properties` and `master.parts`, what an
//! Update does to the master and to the instances of it, and what a window refuses.
//!
//! Each test names the wrong result it catches.

use std::sync::Arc;

use diacraft_doc::data_sets::{Column, ColumnType, Key, NewDataSet};
use diacraft_doc::{CellAddr, CellEdit, Document, Owner, Resolver, Shape, SheetRef, Value as DocValue, WriteOrigin};
use diacraft_engine::test_support::{active_id, is_open, set_master_update_caps, side_document};
use diacraft_engine::{EngineError, Session};
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder};
use serde_json::{Value, json};

use crate::draw::shapes::edit::{doc, drop_shape, id_of};
use crate::sheetview::sheet_cross_pages::session_of;
use crate::stencil::store::stencil_open::{Dir, num as page_num, open, stencil_bytes};
use crate::{blank_session, check_session, run, snapshot};

// ------------------------------------------------------------------------------------------------------------------------------- fixtures

/// The master "Box" (ID 1): one shape, 2 by 1, with a fill of its own.
fn box_master() -> MasterBuilder {
    MasterBuilder::new()
        .name("Box")
        .shape(ShapeBuilder::new(1).cell("Width", "2").cell("Height", "1").cell("PinX", "1").cell("PinY", "0.5").cell("FillForegnd", "2"))
}

/// An instance of Box at (`x`, 5): it holds its pin, its width as inherited (with a saved value) and a height that reads the width.
fn box_instance(id: u32, x: &str) -> ShapeBuilder {
    ShapeBuilder::new(id).master(1).cell("PinX", x).cell("PinY", "5").inh("Width", Some("2")).formula("Height", "Width/2", "1")
}

/// A drawing with Box and two instances of it, 10 and 11.
pub(crate) fn drawing() -> Session {
    let page = PageBuilder::new().shape(box_instance(10, "3")).shape(box_instance(11, "6"));
    session_of(DocBuilder::new().master(1, box_master()).page(1, page).build())
}

/// A member of Pair: 1 by 1, with a pin.
pub(crate) fn member(id: u32, name: &str, x: &str) -> ShapeBuilder {
    ShapeBuilder::new(id).named(name, name).cell("Width", "1").cell("Height", "1").cell("PinX", x).cell("PinY", "0.5")
}

/// The master "Pair" (ID 1): the group 1, "Frame", with the members 2, "Left", and 3, "Right".
fn pair_master() -> MasterBuilder {
    let group = ShapeBuilder::new(1).named("Frame", "Frame").group().cell("Width", "2").cell("Height", "1").cell("PinX", "1").cell("PinY", "0.5");
    MasterBuilder::new().name("Pair").shape(group.child(member(2, "Left", "0.5")).child(member(3, "Right", "1.5")))
}

/// An instance of Pair: the group 10, and a member for each member of the master, 11 holding a fill of its own.
fn pair_instance() -> ShapeBuilder {
    ShapeBuilder::new(10)
        .master(1)
        .group()
        .cell("PinX", "4")
        .cell("PinY", "4")
        .child(ShapeBuilder::new(11).master_shape(2).cell("FillForegnd", "5"))
        .child(ShapeBuilder::new(12).master_shape(3))
}

/// A drawing with Pair and one instance of it.
fn pair_drawing() -> Session {
    session_of(DocBuilder::new().master(1, pair_master()).page(1, PageBuilder::new().shape(pair_instance())).build())
}

/// The number a cell of a shape of a master reads.
fn master_num(d: &Document, master: u32, shape: u32, cell: &str) -> f64 {
    let at = d.find_shape(Owner::Master(master), shape).unwrap_or_else(|| panic!("no shape {shape} in master {master}"));
    Resolver::new(d)
        .resolve(&SheetRef::Shape(at), &CellAddr::direct(cell))
        .and_then(|f| f.value.cell?.value.as_ref()?.number())
        .unwrap_or_else(|| panic!("master {master} shape {shape} {cell}"))
}

/// The shapes of a master, as `(ID, members)` for each top-level shape.
fn master_tree(d: &Document, master: u32) -> Vec<(u32, Vec<u32>)> {
    let list = &d.master(master).unwrap().shapes;
    list.iter().map(|s| (s.id, s.children.iter().map(|c| c.id).collect())).collect()
}

/// The shape `id` of page `page`.
fn shape_on(d: &Document, page: u32, id: u32) -> Arc<Shape> {
    let at = d.find_shape(Owner::Page(page), id).unwrap_or_else(|| panic!("no shape {id} on page {page}"));
    Arc::clone(d.shape(&at).unwrap())
}

/// The members of the shape `id`, as `(ID, MasterShape)`.
pub(crate) fn members_of(d: &Document, page: u32, id: u32) -> Vec<(u32, Option<u32>)> {
    shape_on(d, page, id).children.iter().map(|c| (c.id, c.master_shape)).collect()
}

/// Every `ID` on a page, nested shapes counted.
fn ids_of(d: &Document, page: u32) -> Vec<u32> {
    let mut out = Vec::new();
    let mut stack: Vec<&Shape> = d.page(page).unwrap().shapes.iter().map(|s| &**s).collect();
    while let Some(shape) = stack.pop() {
        out.push(shape.id);
        stack.extend(shape.children.iter().map(|c| &**c));
    }
    out
}

/// The message of a refusal in words, with the session left exactly as it was.
fn refused(s: &mut Session, command: &str, params: Value) -> String {
    let before = snapshot(s);
    let active = active_id(s);
    let e = s.execute(command, &params).expect_err("the call is refused");
    let after = snapshot(s);
    assert!(after.document == before.document && after.undo_steps == before.undo_steps, "{command}: a refusal changes nothing");
    assert_eq!(active_id(s), active, "{command}: a refusal leaves the same document active");
    assert_eq!(check_session(s), Ok(()));
    match &e {
        EngineError::BadParams { msg, .. } | EngineError::Failed { msg, .. } => msg.clone(),
        EngineError::Disabled { reason, .. } => reason.clone(),
        other => panic!("expected a refusal in words, got {other:?}"),
    }
}

/// Sets a cell of the shape `id` of the window's page.
fn set_in_window(s: &mut Session, id: u32, cell: &str, formula: &str) {
    run(s, "sheet.set_cell", json!({"id": id, "page": 1, "cell": cell, "formula": formula}));
}

// ------------------------------------------------------------------------------------------------------------------------------------ V-E1

/// V-E1. `master.edit {master: "Box"}` opens a window that holds the master's shape, a change made there is not the master's until `master.close {update: true}`, and then the master and both
/// instances read it (a width that was inherited with a saved value, and a height that reads it, are worked out again), the instances keep the pin they held, and the whole is one undo step named
/// Edit Master that undo takes back and redo gives again. Catches an update that leaves the instances' saved values as they were, one that loses what an instance holds of its own, and one that is
/// more than one step or has another name.
#[test]
fn an_update_changes_the_master_and_its_instances_in_one_undo_step_named_edit_master() {
    let mut s = drawing();
    let before = snapshot(&s);
    let opened = run(&mut s, "master.edit", json!({"master": "Box"}));
    assert_eq!(opened["document"], "master:1");
    assert_eq!(opened["already_open"], false);
    assert_eq!(active_id(&s), "master:1");
    set_in_window(&mut s, 1, "FillForegnd", "4");
    set_in_window(&mut s, 1, "Width", "3");
    let owner = side_document(&s, "drawing").unwrap();
    assert_eq!(master_num(&owner, 1, 1, "FillForegnd"), 2.0, "the master is not changed before Update");
    assert_eq!(page_num(&owner, 1, 10, "Width"), 2.0);

    let closed = run(&mut s, "master.close", json!({"update": true}));
    assert_eq!(closed["updated"], true);
    assert_eq!(closed["document"], "master:1");
    assert_eq!(closed["instances"], 2);
    assert_eq!(active_id(&s), "drawing", "the drawing is active again");
    assert!(!is_open(&s, "master:1").unwrap(), "the window is closed");
    let d = doc(&s);
    assert_eq!(master_num(d, 1, 1, "FillForegnd"), 4.0);
    assert_eq!(master_num(d, 1, 1, "Width"), 3.0);
    for id in [10, 11] {
        assert_eq!(page_num(d, 1, id, "FillForegnd"), 4.0, "instance {id} reads the new fill");
        assert_eq!(page_num(d, 1, id, "Width"), 3.0, "instance {id} holds the new width");
        assert_eq!(page_num(d, 1, id, "Height"), 1.5, "instance {id}: what reads the width is worked out again");
    }
    assert_eq!(page_num(d, 1, 10, "PinX"), 3.0, "the pin an instance holds stays");
    assert_eq!(page_num(d, 1, 11, "PinX"), 6.0);
    let after = snapshot(&s);
    assert_eq!(after.undo_steps, before.undo_steps + 1, "one step");
    assert_eq!(after.next_undo.as_deref(), Some("Edit Master"));

    run(&mut s, "edit.undo", json!({}));
    let d = doc(&s);
    assert_eq!(master_num(d, 1, 1, "FillForegnd"), 2.0, "undo gives the master back");
    assert_eq!(page_num(d, 1, 10, "Width"), 2.0);
    assert_eq!(page_num(d, 1, 10, "Height"), 1.0);
    run(&mut s, "edit.redo", json!({}));
    let d = doc(&s);
    assert_eq!(master_num(d, 1, 1, "FillForegnd"), 4.0, "redo gives the update again");
    assert_eq!(page_num(d, 1, 11, "Width"), 3.0);
    assert_eq!(check_session(&s), Ok(()));
}

// ------------------------------------------------------------------------------------------------------------------------------------ V-E2

/// V-E2. `master.close {update: false}` closes the window and changes nothing of the drawing: not the master, not an instance, not the history. Catches a close that puts the window's changes
/// back whatever `update` says, and one that makes an undo step for nothing.
#[test]
fn closing_without_update_changes_nothing_and_makes_no_step() {
    let mut s = drawing();
    let before = snapshot(&s);
    run(&mut s, "master.edit", json!({"master": "Box"}));
    set_in_window(&mut s, 1, "FillForegnd", "4");
    let closed = run(&mut s, "master.close", json!({"update": false}));
    assert_eq!(closed["updated"], false);
    assert_eq!(active_id(&s), "drawing");
    assert!(!is_open(&s, "master:1").unwrap());
    let after = snapshot(&s);
    assert!(after.document == before.document, "the drawing is as it was");
    assert_eq!((after.undo_steps, after.redo_steps, after.next_undo), (before.undo_steps, before.redo_steps, before.next_undo));
    assert_eq!(check_session(&s), Ok(()));
}

// ------------------------------------------------------------------------------------------------------------------------------------ V-E3

/// V-E3. A group master edited in its window (a member added and a member deleted) updates the instances' members to follow the master's: the member that stays keeps what it held, the one
/// that went goes, the one that is new is listed with an `ID` of its own on the page, standing for the master's new shape, and holding no cell. Catches an instance left with the members of
/// the old master, one that loses what a kept member held, and a new member given an `ID` another shape of the page has.
#[test]
fn a_group_masters_instances_follow_its_members() {
    let mut s = pair_drawing();
    run(&mut s, "master.edit", json!({"master": "Pair"}));
    let added = id_of(&run(&mut s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[3.0, 3.0], [4.0, 4.0]]})));
    run(&mut s, "shape.add_to_group", json!({"group": 1, "ids": [added]}));
    run(&mut s, "shape.delete", json!({"ids": [3]}));
    run(&mut s, "master.close", json!({"update": true}));

    let d = doc(&s);
    assert_eq!(master_tree(d, 1), [(1, vec![2, added])], "the master holds the window's members");
    let members = members_of(d, 1, 10);
    assert_eq!(members.len(), 2, "{members:?}");
    assert_eq!(members[0], (11, Some(2)), "the member that stays is the same shape");
    let (new_id, stands_for) = members[1];
    assert_eq!(stands_for, Some(added), "the new member stands for the master's new shape");
    assert!(new_id > 12, "a new member's ID is above every ID of the page: {new_id}");
    assert_eq!(ids_of(d, 1).iter().filter(|id| **id == new_id).count(), 1, "and no other shape of the page has it");
    assert!(!ids_of(d, 1).contains(&12), "the member that stood for the deleted shape is gone");
    assert_eq!(page_num(d, 1, 11, "FillForegnd"), 5.0, "a kept member keeps the cell it held");
    let new_member = shape_on(d, 1, new_id);
    assert!(new_member.sheet.cells.is_empty(), "a new member holds no cell");
    assert_eq!(check_session(&s), Ok(()));
}

// ------------------------------------------------------------------------------------------------------------------------------------ V-E4

/// A shape of 2 by 1 inches whose pin is at (`x`, `y`) and which has three connection points: the middle of the left side, of the top and of the right side.
fn pointed(id: u32, x: &str, y: &str) -> ShapeBuilder {
    let point = |shape: ShapeBuilder, ix: u32, px: &str, py: &str| {
        shape.row_cell("Connection", None, diacraft_doc::RowKey::Ix(ix), "X", px).row_cell("Connection", None, diacraft_doc::RowKey::Ix(ix), "Y", py)
    };
    let shape = ShapeBuilder::new(id)
        .cell_u("Width", "2", "IN")
        .cell_u("Height", "1", "IN")
        .cell_u("PinX", x, "IN")
        .cell_u("PinY", y, "IN")
        .cell_u("LocPinX", "1", "IN")
        .cell_u("LocPinY", "0.5", "IN");
    let shape = point(shape, 0, "0", "0.5");
    let shape = point(shape, 1, "1", "1");
    point(shape, 2, "2", "0.5")
}

/// The `Connect` row of an end of a connector: (`ToSheet`, `ToPart`, `ToCell`).
pub(crate) fn glue_of(s: &Session, connector: u32) -> Option<(u32, u32, String)> {
    doc(s)
        .page(1)
        .unwrap()
        .connects
        .iter()
        .find(|c| c.from_sheet == connector && c.from_cell.as_deref() == Some("BeginX"))
        .map(|c| (c.to_sheet, c.to_part.unwrap(), c.to_cell.as_deref().unwrap_or("").to_owned()))
}

pub(crate) fn cell_of(s: &mut Session, id: u32, cell: &str) -> Value {
    run(s, "sheet.cell", json!({"id": id, "cell": cell}))
}

/// V-E4. Box has three connection points, a connector begins on point 1 (the top) of an instance and another on point 2 (the right side), and the window deletes point 1. After Update the first
/// connector is glued to the whole shape, with no reference that reads `#REF!`, and the second is on the point it was on, now row 1 (the rows after the deleted one moved up), its cells naming the
/// new row and its end where it was. Catches an end left naming a row that is another point now, an end left naming a row that is gone, and one that moved.
#[test]
fn a_connector_on_a_point_the_master_lost_is_glued_to_the_whole_shape() {
    let master = MasterBuilder::new().name("Pointed").shape(pointed(1, "1", "0.5"));
    let instance = |id: u32, x: &str| ShapeBuilder::new(id).master(1).cell_u("PinX", x, "IN").cell_u("PinY", "4", "IN");
    let page = PageBuilder::new().shape(instance(10, "3")).shape(instance(11, "9"));
    let mut s = session_of(DocBuilder::new().master(1, master).page(1, page).build());
    let top = id_of(&run(&mut s, "connector.add", json!({"from": {"id": 10, "point": 1}, "to": {"id": 11, "point": 0}})));
    let right = id_of(&run(&mut s, "connector.add", json!({"from": {"id": 10, "point": 2}, "to": {"id": 11, "point": 0}})));
    assert_eq!(glue_of(&s, top), Some((10, 101, "Connections.X2".to_owned())));
    assert_eq!(glue_of(&s, right), Some((10, 102, "Connections.X3".to_owned())));
    let place = cell_of(&mut s, right, "BeginX")["value"].clone();

    run(&mut s, "master.edit", json!({"master": "Pointed"}));
    run(&mut s, "sheet.delete_row", json!({"id": 1, "section": "Connection", "row": 2}));
    run(&mut s, "master.close", json!({"update": true}));

    assert_eq!(glue_of(&s, top), Some((10, 3, "PinX".to_owned())), "the end whose point went is glued to the whole shape");
    let formula = cell_of(&mut s, top, "BeginX")["formula"].to_string();
    assert!(!formula.contains("REF"), "{formula}");
    assert_eq!(glue_of(&s, right), Some((10, 101, "Connections.X2".to_owned())), "the end on the point that moved up names its new row");
    let moved = cell_of(&mut s, right, "BeginX");
    assert_eq!(moved["formula"], "PAR(PNT(Sheet.10!Connections.X2,Sheet.10!Connections.Y2))");
    assert_eq!(moved["value"], place, "and has not moved");
    assert_eq!(check_session(&s), Ok(()));
}

// ------------------------------------------------------------------------------------------------------------------------------------ V-E5

/// V-E5. A built-in master dropped in the window and put in the group is a plain shape in the master after Update, as in the instances' members: it holds no link to the master it came from,
/// holds the cells it had, and the drawing gets no master from the window. Catches a shape of the master that is still an instance of a master the drawing does not have, and a master that
/// leaks from the window into the drawing.
#[test]
fn a_master_dropped_in_the_window_is_made_plain_on_update() {
    let mut s = pair_drawing();
    run(&mut s, "master.edit", json!({"master": "Pair"}));
    let dropped = drop_shape(&mut s, "pentagon", 2.0, 2.0);
    run(&mut s, "shape.add_to_group", json!({"group": 1, "ids": [dropped]}));
    run(&mut s, "master.close", json!({"update": true}));

    let d = doc(&s);
    assert_eq!(d.masters.len(), 1, "the window's master did not come into the drawing");
    assert_eq!(master_tree(d, 1), [(1, vec![2, 3, dropped])]);
    let at = d.find_shape(Owner::Master(1), dropped).unwrap();
    let shape = d.shape(&at).unwrap();
    assert_eq!((shape.master, shape.master_shape), (None, None), "the shape is plain");
    assert!(master_num(d, 1, dropped, "Width") > 0.0, "and holds the size it had");
    let members = members_of(d, 1, 10);
    assert_eq!(members.iter().map(|m| m.1).collect::<Vec<_>>(), [Some(2), Some(3), Some(dropped)], "the instance lists a member for it");
    assert_eq!(check_session(&s), Ok(()));
}

// ------------------------------------------------------------------------------------------------------------------------------------ V-E6

/// V-E6 (one window). Editing a master that is open already gives the window it has, however the master is named, and lists no second one. Catches a second window of the same master.
#[test]
fn a_master_opened_twice_is_one_window() {
    let mut s = drawing();
    let first = run(&mut s, "master.edit", json!({"master": "Box"}));
    run(&mut s, "document.activate", json!({"document": "drawing"}));
    let second = run(&mut s, "master.edit", json!({"master": 1}));
    assert_eq!((first["document"].clone(), second["document"].clone()), (json!("master:1"), json!("master:1")));
    assert_eq!(second["already_open"], true);
    assert_eq!(active_id(&s), "master:1", "the window is the active document");
    let list = run(&mut s, "document.list", json!({}));
    assert_eq!(list["documents"].as_array().unwrap().len(), 2, "the drawing and one window");
}

/// V-E6 (the limit). The ninth window is refused in words, with the eight that are open as they were. Catches a ninth window.
#[test]
fn a_ninth_window_is_refused() {
    let mut built = DocBuilder::new();
    for id in 1..=9 {
        built = built.master(id, MasterBuilder::new().name(&format!("Part {id}")).shape(ShapeBuilder::new(1).cell("Width", "1").cell("Height", "1")));
    }
    let mut s = session_of(built.page(1, PageBuilder::new()).build());
    for id in 1..=8 {
        run(&mut s, "master.edit", json!({"master": id}));
    }
    let words = refused(&mut s, "master.edit", json!({"master": 9}));
    assert!(words.contains("At most 8 master windows"), "{words}");
    let list = run(&mut s, "document.list", json!({}));
    assert_eq!(list["documents"].as_array().unwrap().len(), 9, "the drawing and eight windows");
}

/// V-E6 (the refusals). The window is saved with its drawing, so `file.save` is refused in it; `master.close` with no `update` is refused in words that say what it takes, and the window
/// stays. Catches a save of a master window as a file, and a close that guesses what the person wants.
#[test]
fn a_window_is_not_saved_and_is_closed_only_with_update_said() {
    let mut s = drawing();
    run(&mut s, "master.edit", json!({"master": "Box"}));
    let words = refused(&mut s, "file.save", json!({}));
    assert!(words.contains("master window"), "{words}");
    let words = refused(&mut s, "master.close", json!({}));
    assert!(words.contains("update"), "{words}");
    assert!(is_open(&s, "master:1").unwrap(), "the window stays open");
}

// ------------------------------------------------------------------------------------------------------------------------------------ V-E7

/// V-E7. A master of a stencil open for editing is edited in a window and updated into the stencil's document: its master changes, with one step in the stencil's history named Edit Master that
/// the stencil's undo takes back, and a drawing that took the master from the stencil earlier keeps the copy it took, with no step. Catches an update that goes to the drawing, one that is no
/// step of the stencil, and one that reaches the copy a drawing has.
#[test]
fn a_stencils_master_is_updated_in_the_stencil_and_not_in_a_drawing_that_took_it() {
    let dir = Dir::new();
    let path = dir.write("shapes.vssx", &stencil_bytes());
    let mut s = blank_session();
    let id = open(&mut s, &path)["id"].as_str().unwrap().to_owned();
    run(&mut s, "stencil.edit", json!({"stencil": id}));
    let dropped = id_of(&run(&mut s, "shape.drop", json!({"stencil": id, "master": "Process", "page": 1, "x": 4.0, "y": 4.0})));
    let document = format!("stencil:{id}");
    let drawing = snapshot(&s);
    let steps = diacraft_engine::test_support::side_undo_steps(&s, &document).unwrap();
    let process = |d: &Document| d.masters.iter().find(|m| m.name.as_deref() == Some("Process")).map(|m| m.id).unwrap();
    let width = |d: &Document| master_num(d, process(d), 5, "Width");
    assert_eq!(width(&side_document(&s, &document).unwrap()), 1.5);

    let opened = run(&mut s, "master.edit", json!({"stencil": id, "master": "Process"}));
    assert_eq!(opened["owner"], document);
    set_in_window(&mut s, 5, "Width", "2.5");
    run(&mut s, "master.close", json!({"update": true}));

    assert_eq!(active_id(&s), "drawing");
    let stencil = side_document(&s, &document).unwrap();
    assert_eq!(width(&stencil), 2.5, "the stencil's master changed");
    assert_eq!(diacraft_engine::test_support::side_undo_steps(&s, &document), Some(steps + 1), "one step of the stencil's history");
    let after = snapshot(&s);
    assert!(after.document == drawing.document, "the drawing is as it was");
    assert_eq!((after.undo_steps, after.next_undo), (drawing.undo_steps, drawing.next_undo), "no step of the drawing's history");
    assert_eq!(page_num(doc(&s), 1, dropped, "Width"), 1.5, "the copy the drawing took keeps its size");

    run(&mut s, "document.run", json!({"document": document, "command": "edit.undo"}));
    assert_eq!(width(&side_document(&s, &document).unwrap()), 1.5, "the stencil's undo takes the update back");
    assert_eq!(check_session(&s), Ok(()));
}

// ------------------------------------------------------------------------------------------------------------------------------------ V-E8

/// V-E8. An update that would reach more instances than the cap says, or add more members than it says, is refused in words with nothing changed and the window still open; at the cap it goes
/// through. The test sets lower caps through the test API. Catches an update with no cap, a cap that counts from one more or one less, and a refusal that leaves the master changed.
#[test]
fn an_update_past_the_caps_is_refused_and_changes_nothing() {
    let mut s = drawing();
    set_master_update_caps(&mut s, 1, 1_000);
    run(&mut s, "master.edit", json!({"master": "Box"}));
    set_in_window(&mut s, 1, "FillForegnd", "4");
    let words = refused(&mut s, "master.close", json!({"update": true}));
    assert_eq!(words, "Updating Box would change too many shapes at once: nothing was changed.");
    assert_eq!(master_num(&side_document(&s, "drawing").unwrap(), 1, 1, "FillForegnd"), 2.0, "the master is as it was");
    assert!(is_open(&s, "master:1").unwrap(), "the window is still open");
    set_master_update_caps(&mut s, 2, 0);
    run(&mut s, "master.close", json!({"update": true}));
    assert_eq!(master_num(doc(&s), 1, 1, "FillForegnd"), 4.0, "two instances are within a cap of two, and no member changes within a cap of none");

    let mut s = pair_drawing();
    set_master_update_caps(&mut s, 10, 0);
    run(&mut s, "master.edit", json!({"master": "Pair"}));
    run(&mut s, "shape.delete", json!({"ids": [3]}));
    let words = refused(&mut s, "master.close", json!({"update": true}));
    assert_eq!(words, "Updating Pair would change too many shapes at once: nothing was changed.");
    set_master_update_caps(&mut s, 10, 1);
    run(&mut s, "master.close", json!({"update": true}));
    assert_eq!(members_of(doc(&s), 1, 10), [(11, Some(2))], "one member taken away is one change");
}

// ------------------------------------------------------------------------------------------------------------------------------------ V-E9

/// The text a cell of a master's page sheet reads.
fn page_sheet_text(d: &Document, master: u32, cell: &str) -> Option<String> {
    Resolver::new(d).resolve(&SheetRef::Master(master), &CellAddr::direct(cell)).and_then(|f| Some(f.value.cell?.value.as_ref()?.text().to_owned()))
}

/// V-E9. `master.properties` writes the master's prompt and its search words in one undo step named Master Properties, and undo takes both back. Catches two steps, a prompt that is not
/// written, and keywords written where the search does not read them.
#[test]
fn master_properties_writes_the_prompt_and_the_keywords_in_one_step() {
    let mut s = drawing();
    let before = snapshot(&s);
    let answer = run(&mut s, "master.properties", json!({"master": "Box", "prompt": "A box", "keywords": "crate carton"}));
    assert_eq!(answer["master"], 1);
    let d = doc(&s);
    assert_eq!(d.master(1).unwrap().raw.get("Prompt"), Some("A box"));
    assert_eq!(page_sheet_text(d, 1, "ShapeKeywords").as_deref(), Some("crate carton"));
    let after = snapshot(&s);
    assert_eq!(after.undo_steps, before.undo_steps + 1, "one step");
    assert_eq!(after.next_undo.as_deref(), Some("Master Properties"));
    run(&mut s, "edit.undo", json!({}));
    let d = doc(&s);
    assert_eq!(d.master(1).unwrap().raw.get("Prompt"), None);
    assert_eq!(page_sheet_text(d, 1, "ShapeKeywords"), None);
    assert_eq!(check_session(&s), Ok(()));
}

/// A master whose properties are asked for while a window of it is open is refused in words: Update would write the window's page sheet over the keywords. Catches a write that Update then
/// loses without a word.
#[test]
fn master_properties_of_a_master_open_in_a_window_is_refused() {
    let mut s = drawing();
    run(&mut s, "master.edit", json!({"master": "Box"}));
    run(&mut s, "document.activate", json!({"document": "drawing"}));
    let words = refused(&mut s, "master.properties", json!({"master": "Box", "prompt": "A box"}));
    assert!(words.contains("master window"), "{words}");
}

/// A rename through `master.properties` leaves the `NameU` that a formula reads an instance with no name of its own by (`Disc.7!`), as Rename Master does. Catches a write of both names that
/// leaves the formula reading nothing.
#[test]
fn master_properties_leaves_the_name_an_instance_with_no_name_is_read_by() {
    let master = MasterBuilder::new().name("Disc").shape(ShapeBuilder::new(5).cell("Width", "2").cell("Height", "1"));
    let instance = ShapeBuilder::new(7).master(1).cell("PinX", "3").cell("PinY", "3").cell("Width", "3");
    let reader = ShapeBuilder::new(8).named("Reader", "Reader").formula("Angle", "Disc.7!Width", "3");
    let mut s = session_of(DocBuilder::new().master(1, master).page(1, PageBuilder::new().shape(instance).shape(reader)).build());
    run(&mut s, "master.properties", json!({"master": "Disc", "name": "Wheel"}));
    let master = Arc::clone(doc(&s).master(1).unwrap());
    assert_eq!(master.name.as_deref(), Some("Wheel"));
    assert_eq!(master.name_u.as_deref(), Some("Disc"), "the name `Disc.7!` is read by stays");
    assert_eq!(check_session(&s), Ok(()));
}

// ------------------------------------------------------------------------------------------------------------------------------------ V-E10

/// V-E10. `master.parts` in a window of a group master lists the tree of the master's shapes, the group with its two members, each with its `ID` and name; with no window active it is refused
/// in words. Catches a listing that is flat, one that leaves the names out, and one that answers for the drawing.
#[test]
fn master_parts_lists_the_tree_of_the_windows_master() {
    let mut s = pair_drawing();
    let words = refused(&mut s, "master.parts", json!({}));
    assert!(words.contains("master window"), "{words}");
    run(&mut s, "master.edit", json!({"master": "Pair"}));
    let parts = run(&mut s, "master.parts", json!({}));
    assert_eq!(parts["document"], "master:1");
    assert_eq!(parts["master"], 1);
    let shapes = parts["shapes"].as_array().unwrap();
    assert_eq!(shapes.len(), 1, "{parts}");
    assert_eq!((shapes[0]["id"].clone(), shapes[0]["name"].clone(), shapes[0]["type"].clone()), (json!(1), json!("Frame"), json!("group")));
    let inside = shapes[0]["members"].as_array().unwrap();
    let listed: Vec<(Value, Value)> = inside.iter().map(|m| (m["id"].clone(), m["name"].clone())).collect();
    assert_eq!(listed, [(json!(2), json!("Left")), (json!(3), json!("Right"))]);
}

// ------------------------------------------------------------------------------------------------------------------------------- the icon

/// A drawing whose master Box has a stored icon and `IconUpdate` 1.
fn drawing_with_icon() -> Session {
    let mut s = drawing();
    s.edit("test: give the master an icon", |d| {
        let slot = d.masters.get_mut(0).unwrap();
        let master = Arc::make_mut(slot);
        master.icon = Some(Arc::from("aWNvbg=="));
        let mut pairs: Vec<(String, String)> =
            master.raw.iter().filter(|(n, _)| *n != "IconUpdate").map(|(n, v)| (n.to_owned(), v.to_owned())).collect();
        pairs.push(("IconUpdate".to_owned(), "1".to_owned()));
        master.raw = diacraft_doc::RawAttrs::from_pairs(pairs);
        Ok(())
    })
    .unwrap();
    s
}

/// An Update leaves the master's stored icon and its `IconUpdate` as they were (the icon is drawn again by a command of its own), and so does a close with no update. Catches an Update that drops
/// or changes the icon.
#[test]
fn an_update_keeps_the_stored_icon_and_icon_update() {
    let mut s = drawing_with_icon();
    let held = |s: &Session| {
        let master = Arc::clone(doc(s).master(1).unwrap());
        (master.icon.clone(), master.raw.get("IconUpdate").map(str::to_owned))
    };
    let start = held(&s);
    assert_eq!(start, (Some(Arc::from("aWNvbg==")), Some("1".to_owned())));
    run(&mut s, "master.edit", json!({"master": "Box"}));
    run(&mut s, "master.close", json!({"update": false}));
    assert_eq!(held(&s), start, "a close with no update keeps both");
    run(&mut s, "master.edit", json!({"master": "Box"}));
    set_in_window(&mut s, 1, "FillForegnd", "4");
    run(&mut s, "master.close", json!({"update": true}));
    assert_eq!(master_num(doc(&s), 1, 1, "FillForegnd"), 4.0, "the update went in");
    assert_eq!(held(&s), start, "an Update keeps both");
}

// ------------------------------------------------------------------------------------------------------------------- the master list commands

/// A drawing with the masters Box and Other, and instances of neither.
fn two_masters() -> Session {
    let other = MasterBuilder::new().name("Other").shape(ShapeBuilder::new(1).cell("Width", "1").cell("Height", "1"));
    session_of(DocBuilder::new().master(1, box_master()).master(2, other).page(1, PageBuilder::new()).build())
}

/// Rename Master and Delete Master of a master that is open in a window are refused in words until the window is closed, and then done; while a window is the active document they still name the
/// drawing's masters. Catches a rename of a master whose window would put it back under the old name, and a master command that runs in the window and not in the drawing.
#[test]
fn a_master_open_in_a_window_is_not_renamed_or_deleted_and_the_commands_name_the_drawings_masters() {
    let mut s = two_masters();
    run(&mut s, "master.edit", json!({"master": "Box"}));
    let words = refused(&mut s, "master.rename", json!({"master": "Box", "name": "Crate"}));
    assert!(words.contains("master window"), "{words}");
    let words = refused(&mut s, "master.delete", json!({"masters": ["Box"]}));
    assert!(words.contains("master window"), "{words}");
    // A master that is not open is the drawing's, with the window active.
    run(&mut s, "master.rename", json!({"master": "Other", "name": "Another"}));
    assert_eq!(active_id(&s), "master:1", "the window is still the active document");
    let names: Vec<_> = side_document(&s, "drawing").unwrap().masters.iter().map(|m| m.name.as_deref().unwrap_or("").to_owned()).collect();
    assert_eq!(names, ["Box", "Another"]);
    run(&mut s, "master.close", json!({"update": false}));
    run(&mut s, "master.rename", json!({"master": "Box", "name": "Crate"}));
    run(&mut s, "master.delete", json!({"masters": ["Another"]}));
    assert_eq!(doc(&s).masters.len(), 1);
    assert_eq!(check_session(&s), Ok(()));
}

// ------------------------------------------------------------------------------------------------ a shape of another master in an instance

/// The master "Trio" (ID 2): the group 1 with the members 2, 3 (`middle`) and 4. Its shape 4 has the `ID` that the window gives to a shape it adds to Pair.
fn trio_master(middle: ShapeBuilder) -> MasterBuilder {
    let group = ShapeBuilder::new(1).named("Frame", "Frame").group().cell("Width", "3").cell("Height", "1").cell("PinX", "1.5").cell("PinY", "0.5");
    MasterBuilder::new().name("Trio").shape(group.child(member(2, "A", "0.5")).child(middle).child(member(4, "C", "2.5")))
}

/// An instance of Trio: the group 20 and a member for each of its shapes, 22 holding the width it inherited (with a saved value) when `held_width`, and 23 a fill of its own.
fn trio_instance(held_width: bool) -> ShapeBuilder {
    let middle = ShapeBuilder::new(22).master_shape(3);
    let middle = if held_width { middle.inh("Width", Some("1")) } else { middle };
    ShapeBuilder::new(20)
        .master(2)
        .group()
        .cell("PinX", "8")
        .cell("PinY", "4")
        .child(ShapeBuilder::new(21).master_shape(2))
        .child(middle)
        .child(ShapeBuilder::new(23).master_shape(4).cell("FillForegnd", "7"))
}

/// A drawing whose instance of `pair` (the group 10, with the members 11 and 12) holds an instance of `trio`: a shape of another master, which was added to the group by hand.
fn nested_drawing(pair: MasterBuilder, trio: MasterBuilder, held_width: bool) -> Session {
    let twelve = ShapeBuilder::new(12).master_shape(3);
    let twelve = if held_width { twelve.inh("Width", Some("1")) } else { twelve };
    let outer = ShapeBuilder::new(10)
        .master(1)
        .group()
        .cell("PinX", "4")
        .cell("PinY", "4")
        .child(ShapeBuilder::new(11).master_shape(2).cell("FillForegnd", "5"))
        .child(twelve)
        .child(trio_instance(held_width));
    session_of(DocBuilder::new().master(1, pair).master(2, trio).page(1, PageBuilder::new().shape(outer)).build())
}

/// Opens Pair in a window and adds a rectangle to its group → the shape's `ID` in the window.
fn add_a_shape_to_pair(s: &mut Session) -> u32 {
    run(s, "master.edit", json!({"master": "Pair"}));
    let added = id_of(&run(s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[3.0, 3.0], [4.0, 4.0]]})));
    run(s, "shape.add_to_group", json!({"group": 1, "ids": [added]}));
    added
}

/// An instance of another master inside an instance (a shape of another scope, which stands for nothing of this master) is left as it is by an Update that adds to Pair a shape with the `ID` of a shape of
/// Trio: the new member has an `ID` of its own and no cell, every `ID` of the page is there once, and the instance of Trio and its members are as they were. Catches a new member made as a copy of a
/// member of Trio (an `ID` twice on the page, Trio's cells in Pair's member) and a count of removed members that includes the members of Trio.
#[test]
fn an_update_leaves_an_instance_of_another_master_inside_an_instance_as_it_was() {
    let mut s = nested_drawing(pair_master(), trio_master(member(3, "B", "1.5")), false);
    let trio = shape_on(doc(&s), 1, 20);
    let added = add_a_shape_to_pair(&mut s);
    assert_eq!(added, 4, "the window gives the new shape the ID that a shape of Trio has");
    let closed = run(&mut s, "master.close", json!({"update": true}));
    assert_eq!((closed["members_added"].clone(), closed["members_removed"].clone()), (json!(1), json!(0)));

    let d = doc(&s);
    let mut ids = ids_of(d, 1);
    let count = ids.len();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), count, "every ID of the page is there once");
    assert_eq!(*shape_on(d, 1, 20), *trio, "the instance of Trio and its members are as they were");
    let members = members_of(d, 1, 10);
    assert_eq!(members.len(), 4, "{members:?}");
    assert_eq!(members[2].1, Some(added), "the new member stands for the new shape");
    assert!(members[2].0 > 23, "and has an ID above every ID of the page: {members:?}");
    assert_eq!(members[3], (20, None), "the instance of Trio stays at the end of the group");
    assert!(shape_on(d, 1, members[2].0).sheet.cells.is_empty(), "the new member holds no cell");
    assert_eq!(check_session(&s), Ok(()));
}

/// A width changed on a shape of Pair reaches the members that stand for it, and not a member of the instance of Trio that stands for a shape of Trio with the same `ID`. Catches a saved value of a
/// member of another master replaced by the literal of this master.
#[test]
fn a_width_changed_in_a_master_does_not_reach_a_member_of_another_master() {
    let mut s = nested_drawing(pair_master(), trio_master(member(3, "B", "1.5")), true);
    run(&mut s, "master.edit", json!({"master": "Pair"}));
    set_in_window(&mut s, 3, "Width", "2");
    run(&mut s, "master.close", json!({"update": true}));
    let d = doc(&s);
    assert_eq!(page_num(d, 1, 12, "Width"), 2.0, "the member of Pair's instance takes the new width");
    assert_eq!(page_num(d, 1, 22, "Width"), 1.0, "the member of the instance of Trio keeps the width it held");
}

/// A connection point taken off a shape of Pair does not move the glue of a connector on a member of the instance of Trio that stands for a shape of Trio with the same `ID`. Catches an end of a
/// connector on another master's member put on the whole shape, or renumbered.
#[test]
fn a_connection_point_taken_off_a_master_leaves_the_glue_on_a_member_of_another_master_alone() {
    let frame = ShapeBuilder::new(1).named("Frame", "Frame").group().cell("Width", "4").cell("Height", "1").cell("PinX", "2").cell("PinY", "0.5");
    let pair = MasterBuilder::new().name("Pair").shape(frame.child(member(2, "Left", "0.5")).child(pointed(3, "3", "0.5")));
    let mut s = nested_drawing(pair, trio_master(pointed(3, "1.5", "0.5")), false);
    let connector = id_of(&run(&mut s, "connector.add", json!({"from": {"id": 22, "point": 1}, "to": {"x": 9.0, "y": 9.0}})));
    let glued = glue_of(&s, connector);
    assert_eq!(glued.as_ref().map(|glue| glue.0), Some(22), "the connector is glued to the member of the instance of Trio: {glued:?}");
    let formula = cell_of(&mut s, connector, "BeginX")["formula"].clone();
    run(&mut s, "master.edit", json!({"master": "Pair"}));
    run(&mut s, "sheet.delete_row", json!({"id": 3, "section": "Connection", "row": 2}));
    let closed = run(&mut s, "master.close", json!({"update": true}));
    assert_eq!((closed["ends_on_whole_shape"].clone(), closed["ends_unglued"].clone()), (json!(0), json!(0)));
    assert_eq!(glue_of(&s, connector), glued, "the glue is as it was");
    assert_eq!(cell_of(&mut s, connector, "BeginX")["formula"], formula, "and so is the end's formula");
}

/// A member the person deleted stays deleted after an Update that adds a shape to the master. Catches a deleted member given back with the members of the new master.
#[test]
fn a_member_the_person_deleted_stays_deleted_after_an_update_that_adds_a_shape() {
    let instance = ShapeBuilder::new(10)
        .master(1)
        .group()
        .cell("PinX", "4")
        .cell("PinY", "4")
        .child(ShapeBuilder::new(11).master_shape(2))
        .child(ShapeBuilder::new(12).master_shape(3).deleted());
    let mut s = session_of(DocBuilder::new().master(1, pair_master()).page(1, PageBuilder::new().shape(instance)).build());
    let added = add_a_shape_to_pair(&mut s);
    run(&mut s, "master.close", json!({"update": true}));
    let marks: Vec<(u32, Option<u32>, bool)> = shape_on(doc(&s), 1, 10).children.iter().map(|c| (c.id, c.master_shape, c.del)).collect();
    assert_eq!(marks.len(), 3, "{marks:?}");
    assert_eq!(marks[0], (11, Some(2), false));
    assert_eq!(marks[1], (12, Some(3), true), "the marker of the deleted member is still there");
    assert_eq!((marks[2].1, marks[2].2), (Some(added), false), "and the new member is live");
}

// ------------------------------------------------------------------------------------------------------- what names a member that goes

/// Turns the drawing's Apply after Linking Data off, so that a link makes no data graphic.
fn no_graphics(s: &mut Session) {
    s.edit("test: no graphics", |d| {
        d.write_cell(&SheetRef::Document, &CellAddr::direct("DataGraphicAfterLink"), CellEdit::Value(DocValue::from_text("0")), WriteOrigin::Drawing)
            .unwrap();
        Ok(())
    })
    .unwrap();
}

/// A data set of one column and two rows, added as an import adds one; its `ID`.
fn names_set(s: &mut Session) -> u32 {
    let new = NewDataSet {
        name: "names".to_owned(),
        source: None,
        columns: vec![Column::new("Name", "_VisDM_Name".to_owned()).of_type(ColumnType::String)],
        rows: vec![vec![Some(Box::from("Ann"))], vec![Some(Box::from("Bo"))]],
        key: Key::RowOrder,
        time_refreshed: None,
    };
    s.edit("Import Data", |d| Ok(Arc::make_mut(&mut d.data_sets).add(new).unwrap())).unwrap()
}

/// The shapes linked to row `row` of the set `set`.
fn linked_to(s: &mut Session, set: u32, row: u32) -> Vec<u32> {
    let rows = run(s, "data.rows", json!({"set": set}));
    let found = rows["rows"].as_array().unwrap().iter().find(|r| r["id"] == json!(row)).cloned();
    found.map_or_else(Vec::new, |r| r["shapes"].as_array().unwrap().iter().map(|x| u32::try_from(x["shape"].as_u64().unwrap()).unwrap()).collect())
}

/// How many comments the drawing holds.
fn comments(s: &mut Session) -> u64 {
    run(s, "comment.list", json!({}))["total"].as_u64().unwrap()
}

/// Whether a cell that holds the end of a connector reads the shape 12 by its formula.
fn names_twelve(s: &mut Session, connector: u32) -> bool {
    ["BeginX", "BeginY", "BegTrigger"].iter().any(|cell| cell_of(s, connector, cell)["formula"].to_string().contains("Sheet.12"))
}

/// A connector glued to a member that the window's shape deletes keeps its place, and no `Connect` row and no formula names the member after the Update: the end is a plain point where it was. A comment
/// on the member and its link to data go with it, and one undo gives all of it back. Catches an end left naming a shape that is gone, a comment or a link left for a shape that is not there, and a
/// second undo step.
#[test]
fn a_member_an_update_takes_away_takes_what_names_it_with_it_and_undo_gives_it_back() {
    let mut s = pair_drawing();
    no_graphics(&mut s);
    let set = names_set(&mut s);
    let connector = id_of(&run(&mut s, "connector.add", json!({"from": {"id": 12}, "to": {"x": 9.0, "y": 9.0}})));
    run(&mut s, "comment.add", json!({"text": "Check", "id": 12}));
    run(&mut s, "data.link", json!({"set": set, "row": 1, "shapes": [12]}));
    let glued = glue_of(&s, connector);
    assert_eq!(glued.as_ref().map(|glue| glue.0), Some(12), "the connector is glued to the member: {glued:?}");
    let place = |s: &mut Session| (cell_of(s, connector, "BeginX")["value"].clone(), cell_of(s, connector, "BeginY")["value"].clone());
    let was = place(&mut s);
    assert!(names_twelve(&mut s, connector), "before the Update the end names the member");
    assert_eq!((comments(&mut s), linked_to(&mut s, set, 1)), (1, vec![12]));
    let before = snapshot(&s);

    run(&mut s, "master.edit", json!({"master": "Pair"}));
    run(&mut s, "shape.delete", json!({"ids": [3]}));
    let closed = run(&mut s, "master.close", json!({"update": true}));
    assert_eq!(
        (closed["members_removed"].clone(), closed["ends_unglued"].clone(), closed["ends_on_whole_shape"].clone()),
        (json!(1), json!(1), json!(0))
    );
    let d = doc(&s);
    assert!(!d.page(1).unwrap().connects.iter().any(|c| c.to_sheet == 12 || c.from_sheet == 12), "no Connect row names the member");
    assert_eq!(glue_of(&s, connector), None, "the end is glued to nothing");
    assert!(!names_twelve(&mut s, connector), "and no formula of the end names the member");
    assert_eq!(place(&mut s), was, "the end is where it was");
    assert_eq!((comments(&mut s), linked_to(&mut s, set, 1)), (0, Vec::<u32>::new()), "the comment and the link are gone");
    assert_eq!(snapshot(&s).undo_steps, before.undo_steps + 1, "one step");
    assert_eq!(check_session(&s), Ok(()));

    run(&mut s, "edit.undo", json!({}));
    assert_eq!(glue_of(&s, connector), glued, "undo gives the glue back");
    assert_eq!((comments(&mut s), linked_to(&mut s, set, 1)), (1, vec![12]), "and the comment and the link");
    assert_eq!(check_session(&s), Ok(()));
}

/// A data graphic that shows a member the Update takes away goes with it, and undo gives it back. Catches a graphic left on the page showing nothing.
#[test]
fn a_data_graphic_that_shows_a_member_an_update_takes_away_goes_with_it() {
    let mut s = pair_drawing();
    let set = names_set(&mut s);
    run(&mut s, "data.link", json!({"set": set, "row": 1, "shapes": [12]}));
    run(&mut s, "data_graphic.apply", json!({"design": "sail-tag", "ids": [12], "field": "_VisDM_Name"}));
    let shown = |s: &mut Session| run(s, "data_graphic.list", json!({"page": 1}))["graphics"].as_array().unwrap().len();
    assert_eq!(shown(&mut s), 1, "the member shows the design");
    run(&mut s, "master.edit", json!({"master": "Pair"}));
    run(&mut s, "shape.delete", json!({"ids": [3]}));
    run(&mut s, "master.close", json!({"update": true}));
    assert_eq!(shown(&mut s), 0, "the graphic goes with the member it showed");
    assert_eq!(check_session(&s), Ok(()));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(shown(&mut s), 1, "undo gives it back");
}

// -------------------------------------------------------------------------------------- a member that stays when the member round it goes

/// The master "Nest" (ID 1): the group 1 with the member 2 and the group 3, which holds the members 4 and 5.
fn nest_master() -> MasterBuilder {
    let inner = ShapeBuilder::new(3)
        .named("Inner", "Inner")
        .group()
        .cell("Width", "1")
        .cell("Height", "1")
        .cell("PinX", "2.5")
        .cell("PinY", "0.5")
        .cell("LocPinX", "0.5")
        .cell("LocPinY", "0.5")
        .child(member(4, "P", "0.25"))
        .child(member(5, "Q", "0.75"));
    let group = ShapeBuilder::new(1).named("Frame", "Frame").group().cell("Width", "3").cell("Height", "1").cell("PinX", "1.5").cell("PinY", "0.5");
    MasterBuilder::new().name("Nest").shape(group.child(member(2, "Plain", "0.5")).child(inner))
}

/// An instance of Nest: the group 10, with the member 11 and the group 12, which holds the members 13 and 14. With `ties`, the member 12 names the callout 31 and the member 13 the callout 30.
fn nest_instance(ties: bool) -> ShapeBuilder {
    let tied = |shape: ShapeBuilder, callout: u32| {
        if ties { shape.formula("Relationships", &format!("DEPENDSON(3,Sheet.{callout}!SheetRef())"), "0") } else { shape }
    };
    let inner = tied(ShapeBuilder::new(12).master_shape(3).group(), 31)
        .child(tied(ShapeBuilder::new(13).master_shape(4), 30))
        .child(ShapeBuilder::new(14).master_shape(5));
    ShapeBuilder::new(10).master(1).group().cell("PinX", "4").cell("PinY", "4").child(ShapeBuilder::new(11).master_shape(2)).child(inner)
}

/// A drawing with Nest and one instance of it.
fn nest_drawing() -> Session {
    session_of(DocBuilder::new().master(1, nest_master()).page(1, PageBuilder::new().shape(nest_instance(false))).build())
}

/// Opens Nest in a window, takes the group 3 apart (its members 4 and 5 are members of the group 1 now) and updates → the answer of `master.close`.
fn ungroup_the_inner_group(s: &mut Session) -> Value {
    run(s, "master.edit", json!({"master": "Nest"}));
    run(s, "shape.ungroup", json!({"ids": [3]}));
    run(s, "master.close", json!({"update": true}))
}

/// The `ID`s of the shapes the comments of the drawing are on.
fn comment_shapes(s: &mut Session) -> Vec<u64> {
    run(s, "comment.list", json!({}))["comments"].as_array().unwrap().iter().filter_map(|c| c["shape"].as_u64()).collect()
}

/// How many data graphics the page holds.
fn graphics_shown(s: &mut Session) -> usize {
    run(s, "data_graphic.list", json!({"page": 1}))["graphics"].as_array().unwrap().len()
}

/// The master takes the group 3 apart, so the member 12 goes and the members 13 and 14 that were inside it are members of the group 10 now. A connector glued to the member 13, a comment on it, its
/// link to data and its data graphic are as they were: the member goes on, with its `ID`. Catches what names a member that stays taken away with the member round it, which is not a shape that goes.
#[test]
fn a_member_that_stays_when_the_group_round_it_goes_keeps_its_glue_its_comment_its_link_and_its_graphic() {
    let mut s = nest_drawing();
    let set = names_set(&mut s);
    let connector = id_of(&run(&mut s, "connector.add", json!({"from": {"id": 13}, "to": {"x": 9.0, "y": 9.0}})));
    run(&mut s, "comment.add", json!({"text": "Check", "id": 13}));
    run(&mut s, "data.link", json!({"set": set, "row": 1, "shapes": [13]}));
    run(&mut s, "data_graphic.apply", json!({"design": "sail-tag", "ids": [13], "field": "_VisDM_Name"}));
    let glued = glue_of(&s, connector);
    assert_eq!(glued.as_ref().map(|glue| glue.0), Some(13), "the connector is glued to the member: {glued:?}");
    let formula = cell_of(&mut s, connector, "BeginX")["formula"].clone();
    assert_eq!((comments(&mut s), linked_to(&mut s, set, 1), graphics_shown(&mut s)), (1, vec![13], 1));
    let before = snapshot(&s);

    let closed = ungroup_the_inner_group(&mut s);
    assert_eq!(members_of(doc(&s), 1, 10), [(11, Some(2)), (13, Some(4)), (14, Some(5))], "the member 13 keeps its ID, one level up");
    assert_eq!(
        (closed["members_removed"].clone(), closed["members_added"].clone(), closed["ends_unglued"].clone(), closed["ends_on_whole_shape"].clone()),
        (json!(1), json!(0), json!(0), json!(0))
    );
    assert_eq!(glue_of(&s, connector), glued, "the glue is as it was");
    assert_eq!(cell_of(&mut s, connector, "BeginX")["formula"], formula, "and so is the end's formula");
    assert_eq!((comments(&mut s), comment_shapes(&mut s)), (1, vec![13]), "the comment is on the member");
    assert_eq!(linked_to(&mut s, set, 1), vec![13], "and so is the link");
    assert_eq!(graphics_shown(&mut s), 1, "and the data graphic stays");
    assert_eq!(snapshot(&s).undo_steps, before.undo_steps + 1, "one step");
    assert_eq!(check_session(&s), Ok(()));

    run(&mut s, "edit.undo", json!({}));
    assert_eq!(members_of(doc(&s), 1, 12), [(13, Some(4)), (14, Some(5))], "undo gives the group its members back");
    assert_eq!(glue_of(&s, connector), glued);
}

/// What names the group that goes is forgotten, as a delete forgets it, and what names its former member is not, in the same Update: the connector glued to the group comes off (one end), the one
/// on the member is still glued, and the comment on the group goes and the one on the member stays. Catches an Update that forgets both or neither.
#[test]
fn what_names_the_group_that_goes_is_forgotten_and_what_names_its_former_member_is_not() {
    let mut s = nest_drawing();
    let on_group = id_of(&run(&mut s, "connector.add", json!({"from": {"id": 12}, "to": {"x": 9.0, "y": 9.0}})));
    let on_member = id_of(&run(&mut s, "connector.add", json!({"from": {"id": 13}, "to": {"x": 9.0, "y": 8.0}})));
    run(&mut s, "comment.add", json!({"text": "Group", "id": 12}));
    run(&mut s, "comment.add", json!({"text": "Member", "id": 13}));
    let (group_glue, member_glue) = (glue_of(&s, on_group), glue_of(&s, on_member));
    assert_eq!((group_glue.as_ref().map(|glue| glue.0), member_glue.as_ref().map(|glue| glue.0)), (Some(12), Some(13)));
    assert_eq!(comment_shapes(&mut s), vec![12, 13]);

    let closed = ungroup_the_inner_group(&mut s);
    assert_eq!((closed["members_removed"].clone(), closed["ends_unglued"].clone()), (json!(1), json!(1)), "one end came off: the one on the group");
    assert_eq!(glue_of(&s, on_group), None, "the end on the group is a plain point");
    assert_eq!(glue_of(&s, on_member), member_glue, "the end on the member is glued as it was");
    assert_eq!(comment_shapes(&mut s), vec![13], "the comment on the group went and the one on the member stayed");
    assert_eq!(check_session(&s), Ok(()));
}

/// The callout tied to the member that stays is still on the page and the callout tied to the group that goes is taken out with it. Catches a callout of a member that stays taken for one of a shape that
/// goes, and one of the shape that goes left on the page pointing at nothing.
#[test]
fn a_callout_of_a_member_that_stays_stays_and_one_of_the_group_that_goes_goes() {
    let callout = |id: u32, target: u32| {
        ShapeBuilder::new(id).cell("Width", "1").cell("Height", "1").cell("PinX", "8").cell("PinY", "8").formula(
            "Relationships",
            &format!("DEPENDSON(6,Sheet.{target}!SheetRef())"),
            "0",
        )
    };
    let page = PageBuilder::new().shape(nest_instance(true)).shape(callout(30, 13)).shape(callout(31, 12));
    let mut s = session_of(DocBuilder::new().master(1, nest_master()).page(1, page).build());
    assert!(ids_of(doc(&s), 1).contains(&30) && ids_of(doc(&s), 1).contains(&31));

    ungroup_the_inner_group(&mut s);
    let ids = ids_of(doc(&s), 1);
    assert!(ids.contains(&30), "the callout of the member that stays is on the page: {ids:?}");
    assert!(!ids.contains(&31), "the callout of the group that went is not: {ids:?}");
    assert_eq!(check_session(&s), Ok(()));
}
