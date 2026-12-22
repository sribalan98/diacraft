//! What an Update of a master leaves undone, and what Rename Master and Delete Master miss about a `USE`, through `Session::execute` as the control channel, the CLI and MCP call the commands:
//! a write to a connector that is a member of an instance, a number written to a stored master, the line jumps of a page after members go, a `USE` that finds a master by its `Name`
//! and a `USE` in the document's own sheet.
//!
//! Each test names the wrong result it catches.

use std::sync::Arc;

use diacraft_doc::{Cell, Owner, Shape, ShapeList, Value as CellValue};
use diacraft_engine::{EngineError, Session};
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder};
use serde_json::{Value, json};

use crate::draw::data::hyperlinks::edit_shape;
use crate::draw::shapes::edit::{doc, id_of};
use crate::master_window::master_window::{cell_of, drawing, glue_of, member, members_of};
use crate::sheetview::sheet_cross_pages::session_of;
use crate::support::native_common::Dir;
use crate::{blank_session, check_session, run, snapshot};

const RING: &str = "{00000000-0000-0000-0000-000000000001}";

/// The message of a refusal in words, with the session left exactly as it was.
fn refused(s: &mut Session, command: &str, params: Value) -> String {
    let before = snapshot(s);
    let e = s.execute(command, &params).expect_err("the call is refused");
    assert_eq!(snapshot(s), before, "{command}: a refusal changes nothing");
    assert_eq!(check_session(s), Ok(()));
    match &e {
        EngineError::BadParams { msg, .. } | EngineError::Failed { msg, .. } => msg.clone(),
        other => panic!("expected a refusal in words, got {other:?}"),
    }
}

// ----------------------------------------------------------------------------------------------------- a write to a member that stays

/// The master "Link" (ID 1): the group 1 with the members 2, "Left", 3, "Right", and 4, "Wire".
fn link_master() -> MasterBuilder {
    let frame = ShapeBuilder::new(1).named("Frame", "Frame").group().cell("Width", "3").cell("Height", "1").cell("PinX", "1.5").cell("PinY", "0.5");
    MasterBuilder::new().name("Link").shape(frame.child(member(2, "Left", "0.5")).child(member(3, "Right", "2.5")).child(member(4, "Wire", "1.5")))
}

/// A drawing with Link and one instance of it, the group 10 with the members 11 and 12; the member 13 for the wire is made by [`wire_between_members`].
fn link_drawing() -> Session {
    let instance = ShapeBuilder::new(10)
        .master(1)
        .group()
        .cell("PinX", "4")
        .cell("PinY", "4")
        .child(ShapeBuilder::new(11).master_shape(2))
        .child(ShapeBuilder::new(12).master_shape(3));
    session_of(DocBuilder::new().master(1, link_master()).page(1, PageBuilder::new().shape(instance)).build())
}

/// Adds a connector glued to the members 11 and 12 of the instance 10 and makes it a member of the instance that stands for the master's shape 4: it holds the glue cells of its own, as a
/// member that is a connector does. → its `ID`.
fn wire_between_members(s: &mut Session) -> u32 {
    let wire = id_of(&run(s, "connector.add", json!({"from": {"id": 11}, "to": {"id": 12}})));
    s.edit("test: the connector becomes a member", |d| {
        let page = Arc::make_mut(d.pages.get_mut(0).expect("a page"));
        let at = page.shapes.iter().position(|shape| shape.id == wire).expect("the connector is on the page");
        let mut moved = Shape::clone(page.shapes.get(at).expect("the connector"));
        moved.master_shape = Some(4);
        page.remove_shape(at);
        let host = page.shapes.iter().position(|shape| shape.id == 10).expect("the instance");
        let host = Arc::make_mut(page.shapes.get_mut(host).expect("the instance"));
        host.edit_members(|members| {
            let mut all: Vec<Arc<Shape>> = members.iter().cloned().collect();
            all.push(Arc::new(moved));
            *members = ShapeList::from_vec(all);
        });
        Ok(())
    })
    .expect("the connector moves into the instance");
    wire
}

/// Whether one of the cells `cells` of the shape `id` holds a formula that reads the shape `sheet`.
fn reads(s: &mut Session, id: u32, cells: [&str; 3], sheet: &str) -> bool {
    cells.iter().any(|cell| cell_of(s, id, cell)["formula"].to_string().contains(sheet))
}

/// A connector that is a member of an instance, glued at one end to a member the Update takes away: the end comes off with no formula that reads the shape that is gone, and the end that is
/// glued to a member that stays is glued as it was. Catches a write to a member that stays, which the Update puts back as it was planned before the write: an end whose formulas read a shape that
/// is not there, with no `Connect` row for it.
#[test]
fn a_connector_that_is_a_member_loses_the_glue_to_a_member_that_goes_and_keeps_the_rest() {
    let mut s = link_drawing();
    let wire = wire_between_members(&mut s);
    assert_eq!(members_of(doc(&s), 1, 10), [(11, Some(2)), (12, Some(3)), (wire, Some(4))], "the wire is a member");
    assert!(reads(&mut s, wire, ["EndX", "EndY", "EndTrigger"], "Sheet.12"), "before the Update the end reads the member 12");
    let end = (cell_of(&mut s, wire, "EndX")["value"].clone(), cell_of(&mut s, wire, "EndY")["value"].clone());
    let begin_glue = glue_of(&s, wire).map(|glue| glue.0);
    assert_eq!(begin_glue, Some(11));
    let before = snapshot(&s);

    run(&mut s, "master.edit", json!({"master": "Link"}));
    run(&mut s, "shape.delete", json!({"ids": [3]}));
    let closed = run(&mut s, "master.close", json!({"update": true}));

    assert_eq!((closed["members_removed"].clone(), closed["ends_unglued"].clone()), (json!(1), json!(1)));
    assert_eq!(members_of(doc(&s), 1, 10), [(11, Some(2)), (wire, Some(4))], "the wire stays a member");
    assert!(!reads(&mut s, wire, ["EndX", "EndY", "EndTrigger"], "Sheet.12"), "no formula of the end reads the member that went");
    assert_eq!((cell_of(&mut s, wire, "EndX")["value"].clone(), cell_of(&mut s, wire, "EndY")["value"].clone()), end, "the end is where it was");
    assert!(reads(&mut s, wire, ["BeginX", "BeginY", "BegTrigger"], "Sheet.11"), "the other end is glued to the member that stays");
    assert_eq!(glue_of(&s, wire).map(|glue| glue.0), Some(11), "and its Connect row is as it was");
    assert!(!doc(&s).page(1).unwrap().connects.iter().any(|c| c.to_sheet == 12 || c.from_sheet == 12), "no Connect row names the member that went");
    assert_eq!(snapshot(&s).undo_steps, before.undo_steps + 1, "one step");
    assert_eq!(check_session(&s), Ok(()));

    run(&mut s, "edit.undo", json!({}));
    assert!(reads(&mut s, wire, ["EndX", "EndY", "EndTrigger"], "Sheet.12"), "undo gives the glue back");
    assert_eq!(check_session(&s), Ok(()));
}

// ----------------------------------------------------------------------------------------------------- a number written to a stored master

/// The number an instance reads for `cell`.
fn number_of(s: &mut Session, id: u32, cell: &str) -> Option<f64> {
    cell_of(s, id, cell)["value"].as_f64()
}

/// A number written to a cell of a stored master's shape, in place of another number, is read by the instances that kept the old one as their inherited value. Catches an instance that goes
/// on reading the number the master held, since the cell was a number before and not a formula.
#[test]
fn a_number_written_over_another_number_in_a_stored_master_reaches_the_instances() {
    let mut s = drawing();
    assert_eq!((number_of(&mut s, 10, "Width"), number_of(&mut s, 11, "Width")), (Some(2.0), Some(2.0)));
    run(&mut s, "sheet.set_cell", json!({"master": 1, "id": 1, "cell": "Width", "formula": "3"}));
    assert_eq!((number_of(&mut s, 10, "Width"), number_of(&mut s, 11, "Width")), (Some(3.0), Some(3.0)), "both instances read the new width");
    assert_eq!(number_of(&mut s, 10, "Height"), Some(1.5), "and what reads it is worked out again");
    assert_eq!(check_session(&s), Ok(()));
}

// ----------------------------------------------------------------------------------------------------- the line jumps after members go

/// An instance of "Link" with a connector glued to its member 12 that a file made (no route of DiaCraft's), and a level connector of DiaCraft's across it, which jumps over it.
fn jumping_drawing() -> (Session, u32, u32) {
    let mut s = link_drawing();
    let file_made = id_of(&run(&mut s, "connector.add", json!({"from": {"id": 12}, "to": {"x": 5.0, "y": 9.0}})));
    let across = id_of(&run(&mut s, "connector.add", json!({"from": {"x": 0.5, "y": 6.5}, "to": {"x": 9.5, "y": 6.5}})));
    edit_shape(&mut s, file_made, |shape| {
        Arc::make_mut(&mut shape.sheet).sections.retain(|section| section.name.as_str() != "User");
    });
    (s, file_made, across)
}

/// The rows of the geometry of the connector `id`.
fn legs(s: &Session, id: u32) -> usize {
    let at = doc(s).find_shape(Owner::Page(1), id).expect("the connector");
    let shape = doc(s).shape(&at).expect("the shape");
    shape.sheet.sections.iter().filter(|section| section.name.as_str() == "Geometry").map(|section| section.rows.len()).sum()
}

/// The connector across another that was glued to a member the Update takes away: that connector is no connector for jumps once its glue is gone (a connector a file made, with no route of
/// DiaCraft's), so the one across it is plain again. Catches jumps over a line that takes no part in them.
#[test]
fn the_jumps_over_a_connector_that_lost_its_glue_to_a_member_are_taken_away() {
    let (mut s, file_made, across) = jumping_drawing();
    assert_eq!(legs(&s, across), 4, "before the Update the level connector jumps over the connector glued to the member");
    run(&mut s, "master.edit", json!({"master": "Link"}));
    run(&mut s, "shape.delete", json!({"ids": [3]}));
    run(&mut s, "master.close", json!({"update": true}));
    assert!(glue_of(&s, file_made).is_none(), "the connector came off the member");
    assert_eq!(legs(&s, across), 2, "and the level connector is plain");
    assert_eq!(check_session(&s), Ok(()));
}

// ----------------------------------------------------------------------------------------------------- a USE by name and in the document's sheet

/// A drawing with the masters "Box" and "Ring", a shape of Box that holds `USE("Ring")` in a cell, and `ring_name_u` as the `NameU` of Ring. The masters have the identities of a file.
fn using_ring(ring_name_u: Option<&str>) -> Session {
    let mut s = blank_session();
    let shape = id_of(&run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 1, "x": 3.0, "y": 3.0})));
    let spare = id_of(&run(&mut s, "shape.drop", json!({"master": "ellipse", "page": 1, "x": 6.0, "y": 3.0})));
    run(&mut s, "shape.delete", json!({"ids": [spare]}));
    s.edit("test: name the masters", |d| {
        for (at, (name, name_u)) in [("Box", Some("Box")), ("Ring", ring_name_u)].into_iter().enumerate() {
            let master = Arc::make_mut(d.masters.get_mut(at).expect("two masters"));
            master.name = Some(Arc::from(name));
            master.name_u = name_u.map(Arc::from);
            master.unique_id = Some(Arc::from(format!("{{00000000-0000-0000-0000-00000000000{at}}}").as_str()));
        }
        Ok(())
    })
    .expect("the masters are named");
    assert_eq!(shape, 1, "the shape that holds the USE is the first shape of the page");
    edit_shape(&mut s, shape, |target| {
        Arc::make_mut(&mut target.sheet)
            .cells
            .insert("LineColor".into(), Cell::with_formula("IF(Width>1,USE(\"Ring\"),0)", CellValue::from_number(1.0)));
    });
    s
}

/// The `UniqueID` of the master a `USE` of `name` finds in the drawing of `s`.
fn found(s: &Session, name: &str) -> Option<String> {
    let names = diacraft_vsdx::MasterNames::of(doc(s).masters.iter());
    names.find(name).and_then(|master| master.unique_id.as_deref().map(str::to_owned))
}

/// The names of the master `UniqueID` `id`: `(Name, NameU)`.
fn names_of(s: &Session, id: &str) -> (Option<String>, Option<String>) {
    let master = doc(s).masters.iter().find(|m| m.unique_id.as_deref() == Some(id)).expect("the master");
    (master.name.as_deref().map(str::to_owned), master.name_u.as_deref().map(str::to_owned))
}

/// A master with no `NameU` that a `USE` finds by its `Name` is renamed, and the `USE` finds it still: its old `Name` is its `NameU` from then on, one undo gives both names back, and the
/// `USE` finds it after a save as a `.vsdx` and a reopening. Catches a `USE` that finds nothing after the rename, a rename that leaves the `NameU` empty, and one undo that leaves a name.
#[test]
fn a_master_a_use_finds_by_its_name_alone_keeps_its_old_name_as_its_universal_name_when_it_has_none() {
    let mut s = using_ring(None);
    assert_eq!(found(&s, "Ring").as_deref(), Some(RING));
    run(&mut s, "master.rename", json!({"master": "Ring", "name": "Hoop"}));
    assert_eq!(names_of(&s, RING), (Some("Hoop".to_owned()), Some("Ring".to_owned())));
    assert_eq!(found(&s, "Ring").as_deref(), Some(RING), "the USE finds the master it found");
    assert_eq!(check_session(&s), Ok(()));

    let dir = Dir::new();
    let path = dir.path("ring.vsdx");
    run(&mut s, "file.save_as", json!({"path": path}));
    let mut again = Session::isolated();
    run(&mut again, "file.open", json!({"path": path}));
    assert_eq!(found(&again, "Ring").as_deref(), Some(RING), "and still does after a save and a reopening");
    assert_eq!(names_of(&again, RING), (Some("Hoop".to_owned()), Some("Ring".to_owned())));

    run(&mut s, "edit.undo", json!({}));
    assert_eq!(names_of(&s, RING), (Some("Ring".to_owned()), None), "one undo takes both names back");
    assert_eq!(found(&s, "Ring").as_deref(), Some(RING));
}

/// The same through `master.properties`, whose name goes through the rule of Rename Master. Catches a name written there that loses the `USE`.
#[test]
fn master_properties_keeps_the_old_name_a_use_finds_a_master_by() {
    let mut s = using_ring(None);
    run(&mut s, "master.properties", json!({"master": "Ring", "name": "Hoop"}));
    assert_eq!(names_of(&s, RING), (Some("Hoop".to_owned()), Some("Ring".to_owned())));
    assert_eq!(found(&s, "Ring").as_deref(), Some(RING));
}

/// A master no `USE` names has no `NameU` given by a rename. Catches a rename that adds a `NameU` to every master.
#[test]
fn a_master_no_use_names_gets_no_universal_name_from_a_rename() {
    let mut s = using_ring(None);
    run(&mut s, "shape.delete", json!({"ids": [1]}));
    run(&mut s, "master.rename", json!({"master": "Ring", "name": "Hoop"}));
    assert_eq!(names_of(&s, RING), (Some("Hoop".to_owned()), None));
}

/// A master with another `NameU` that a `USE` finds by its `Name` is refused, in words that name the `NameU`, and nothing changes: the rename would lose the `USE`, and the `NameU` is the name
/// other drawings find the master by. Catches a rename that goes on and loses the `USE`.
#[test]
fn a_master_with_another_universal_name_that_a_use_finds_by_its_name_is_not_renamed() {
    let mut s = using_ring(Some("RingU"));
    assert_eq!(found(&s, "Ring").as_deref(), Some(RING));
    let said = refused(&mut s, "master.rename", json!({"master": "Ring", "name": "Hoop"}));
    assert!(said.starts_with("Ring is found by name by a USE in a cell of this drawing, and it has another universal name"), "{said}");
    assert!(said.contains("RingU"), "{said}");
    let said = refused(&mut s, "master.properties", json!({"master": "Ring", "name": "Hoop"}));
    assert!(said.contains("another universal name"), "{said}");
    // The universal name is the one a USE finds by too, and a rename of the name is free then.
    let mut s = using_ring(Some("RingU"));
    edit_shape(&mut s, 1, |target| {
        Arc::make_mut(&mut target.sheet)
            .cells
            .insert("LineColor".into(), Cell::with_formula("IF(Width>1,USE(\"RingU\"),0)", CellValue::from_number(1.0)));
    });
    run(&mut s, "master.rename", json!({"master": "Ring", "name": "Hoop"}));
    assert_eq!(names_of(&s, RING), (Some("Hoop".to_owned()), Some("RingU".to_owned())));
    assert_eq!(found(&s, "RingU").as_deref(), Some(RING));
}

/// The old `Name` would be the `NameU` of a master that has none, and another master holds that name: the rename is refused in words and nothing changes. Catches a `NameU` that two masters
/// share.
#[test]
fn a_name_another_master_holds_is_not_given_as_a_universal_name() {
    let mut s = using_ring(None);
    let spare = id_of(&run(&mut s, "shape.drop", json!({"master": "pentagon", "page": 1, "x": 8.0, "y": 3.0})));
    run(&mut s, "shape.delete", json!({"ids": [spare]}));
    s.edit("test: another master called Ring", |d| {
        let other = Arc::make_mut(d.masters.get_mut(2).expect("a third master"));
        other.name_u = Some(Arc::from("Ring Three"));
        other.name = Some(Arc::from("RING"));
        Ok(())
    })
    .expect("the other master is named");
    assert_eq!(found(&s, "Ring").as_deref(), Some(RING), "the USE finds the first master of that name");
    let said = refused(&mut s, "master.rename", json!({"master": "Ring", "name": "Hoop"}));
    assert!(said.contains("another master holds that name too"), "{said}");
}

/// A `USE` in the document's own sheet is a use of the master: Delete Master refuses it in words. Catches a delete of a master the document's own cells name.
#[test]
fn a_use_in_the_documents_own_sheet_is_a_use_of_the_master() {
    let mut s = using_ring(Some("Ring"));
    run(&mut s, "shape.delete", json!({"ids": [1]}));
    run(&mut s, "master.delete", json!({"masters": ["Ring"]}));
    assert_eq!(doc(&s).masters.len(), 1, "with no USE the master goes");

    let mut s = using_ring(Some("Ring"));
    run(&mut s, "shape.delete", json!({"ids": [1]}));
    s.edit("test: a USE in the document's sheet", |d| {
        Arc::make_mut(&mut d.sheet).cells.insert("TestPattern".into(), Cell::with_formula("USE(\"Ring\")", CellValue::from_number(1.0)));
        Ok(())
    })
    .expect("the cell is written");
    let said = refused(&mut s, "master.delete", json!({"masters": ["Ring"]}));
    assert_eq!(said, "Ring is used by 1 document sheet in this drawing: change them first");
}

/// A `USE` in the document's own sheet that finds the master by its universal name keeps that name through a rename, as one in a shape does. Catches a rename that writes the new name to `NameU`.
#[test]
fn a_use_in_the_documents_own_sheet_keeps_the_universal_name_through_a_rename() {
    let mut s = using_ring(Some("Ring"));
    run(&mut s, "shape.delete", json!({"ids": [1]}));
    s.edit("test: a USE in the document's sheet", |d| {
        Arc::make_mut(&mut d.sheet).cells.insert("TestPattern".into(), Cell::with_formula("USE(\"Ring\")", CellValue::from_number(1.0)));
        Ok(())
    })
    .expect("the cell is written");
    run(&mut s, "master.rename", json!({"master": "Ring", "name": "Hoop"}));
    assert_eq!(names_of(&s, RING), (Some("Hoop".to_owned()), Some("Ring".to_owned())));
    assert_eq!(found(&s, "Ring").as_deref(), Some(RING));
}
