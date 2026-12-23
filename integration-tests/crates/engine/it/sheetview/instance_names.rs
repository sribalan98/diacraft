//! An inherited formula is shown with the numbers that the shapes have on the page, wherever it is shown or
//! handed out, and its text written back means the same shapes.

use diacraft_doc::{CellAddr, Document, Owner, Resolver, RowKey, ShapeRef, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::sheetview::{self, MAX_LINES_PER_READ, Outline};
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder};
use serde_json::{Value, json};

use crate::draw::shapes::edit::{doc, id_of};
use crate::sheetview::sheet_cross_pages::session_of;
use crate::{blank_session, run, snapshot};

/// Bibb Lettuce dropped twice, and the `ID` of the second: a group whose master's group has another number.
fn two_plants() -> (Session, u32) {
    let mut s = blank_session();
    run(&mut s, "stencil.open", json!({"id": "crops-vegetables"}));
    let mut drop = |x: f64| run(&mut s, "shape.drop", json!({"stencil": "crops-vegetables", "master": "Bibb Lettuce", "page": 1, "x": x, "y": 4.0}));
    drop(2.0);
    let second = drop(5.0);
    let group = id_of(&second);
    (s, group)
}

/// The first member of the group `id` of page 1.
fn member_of(d: &Document, id: u32) -> u32 {
    let at = d.find_shape(Owner::Page(1), id).unwrap();
    d.shape(&at.child(0)).unwrap().id
}

fn cell(s: &mut Session, id: u32, name: &str) -> Value {
    run(s, "sheet.cell", json!({"page": 1, "id": id, "cell": name}))
}

/// The formula of the cell `name` in the lines `sheet.read` gives of the shape `id`.
fn read_formula(s: &mut Session, id: u32, name: &str) -> String {
    let answer = run(s, "sheet.read", json!({"page": 1, "id": id, "count": MAX_LINES_PER_READ}));
    let cells = answer["lines"].as_array().unwrap().iter().flat_map(|line| line["cells"].as_array().unwrap().iter());
    let found = cells.filter(|c| c["ref"] == name).map(|c| c["formula"].as_str().unwrap().to_owned()).next();
    found.unwrap_or_else(|| panic!("no cell {name} in the sheet of {id}"))
}

#[test]
fn an_inherited_formula_names_the_group_of_the_page_wherever_it_is_handed_out() {
    let (mut s, group) = two_plants();
    let member = member_of(doc(&s), group);
    let expected = format!("GUARD(Sheet.{group}!Width*0.5)");
    let drawing = snapshot(&s).document;

    let shown = cell(&mut s, member, "PinX");
    assert_eq!(shown["formula"], json!(expected), "sheet.cell");
    assert_eq!(shown["origin"], json!("inherited"));
    assert_eq!(read_formula(&mut s, member, "PinX"), expected, "sheet.read, which the window shows");

    let tried = run(&mut s, "sheet.evaluate", json!({"page": 1, "id": member, "cell": "PinX", "formula": shown["formula"]}));
    assert_eq!(tried["value"], shown["value"], "the text as read works out to the value of the cell");
    assert!(snapshot(&s).document == drawing, "showing a formula changes nothing that a save writes");
}

#[test]
fn the_text_as_read_written_back_keeps_the_value_and_follows_the_same_group() {
    let (mut s, group) = two_plants();
    let member = member_of(doc(&s), group);
    let before = cell(&mut s, member, "PinX");
    let text = before["formula"].clone();

    run(&mut s, "sheet.set_cell", json!({"page": 1, "id": member, "cell": "PinX", "formula": text, "force": true}));
    let held = cell(&mut s, member, "PinX");
    assert_eq!((&held["origin"], &held["formula"], &held["value"]), (&json!("local"), &text, &before["value"]));

    run(&mut s, "edit.undo", json!({}));
    let back = cell(&mut s, member, "PinX");
    assert_eq!(
        (&back["origin"], &back["formula"], &back["value"]),
        (&json!("inherited"), &text, &before["value"]),
        "one undo gives the inherited cell back"
    );

    run(&mut s, "edit.redo", json!({}));
    let width = cell(&mut s, group, "Width")["value"].as_f64().unwrap();
    run(&mut s, "sheet.set_cell", json!({"page": 1, "id": group, "cell": "Width", "formula": format!("{} in", width * 3.0), "force": true}));
    let wider = cell(&mut s, group, "Width")["value"].as_f64().unwrap();
    let sized = cell(&mut s, member, "PinX")["value"].as_f64().unwrap();
    assert!((sized - wider * 0.5).abs() < 1.0e-9, "the member follows its own group: {sized} in a group {wider} wide");
}

/// A group master whose shape 6 reads the group, two members and a member that the instance below does not have; the instance is shape 20 with members 21 to 23,
/// and the page holds a shape 7 of its own.
fn synthetic() -> Session {
    let user = |name: &str| RowKey::name(name);
    let reader = ShapeBuilder::new(6)
        .formula("Width", "Sheet.5!Width*0.5", "2")
        .formula("PinX", "Sheet.7!PinX+Sheet.8!PinX", "3")
        .formula("PinY", "Sheet.7!PinY", "1")
        .formula("Height", "Sheet.9!Height", "3")
        .row_formula("Property", None, user("Size"), "Value", "Sheet.7!PinX", "1")
        .row_formula("User", None, user("visAltText"), "Value", "Sheet.7!PinX&\"\"", "1");
    let top = ShapeBuilder::new(5)
        .group()
        .cell("Width", "4")
        .child(reader)
        .child(ShapeBuilder::new(7).cell("PinX", "1").cell("PinY", "1"))
        .child(ShapeBuilder::new(8).cell("PinX", "2"))
        .child(ShapeBuilder::new(9).cell("Height", "3"));
    let member = ShapeBuilder::new(21).master_shape(6).row_formula("User", None, user("Own"), "Value", "Sheet.7!Width", "1");
    let instance = ShapeBuilder::new(20)
        .master(1)
        .group()
        .cell("Width", "8")
        .child(member)
        .child(ShapeBuilder::new(22).master_shape(7))
        .child(ShapeBuilder::new(23).master_shape(8));
    let document = DocBuilder::new()
        .master(1, MasterBuilder::new().name("Group").shape(top))
        .page(1, PageBuilder::new().name("Page-1").shape(instance).shape(ShapeBuilder::new(7).cell("Width", "1")))
        .build();
    session_of(document)
}

#[test]
fn a_name_of_a_member_is_the_member_of_the_instance_and_a_name_that_stands_for_nothing_stays() {
    let mut s = synthetic();
    let formula = |s: &mut Session, name: &str| cell(s, 21, name)["formula"].as_str().unwrap().to_owned();
    assert_eq!(formula(&mut s, "Width"), "Sheet.20!Width*0.5", "the master's one top shape is the instance");
    assert_eq!(formula(&mut s, "PinX"), "Sheet.22!PinX+Sheet.23!PinX", "members are the members that stand for them");
    assert_eq!(formula(&mut s, "PinY"), "Sheet.22!PinY");
    assert_eq!(formula(&mut s, "Height"), "Sheet.9!Height", "no member stands for 9");
    assert_eq!(formula(&mut s, "User.Own.Value"), "Sheet.7!Width", "a formula of the shape's own is as it was written");
}

#[test]
fn shape_data_and_alt_text_hand_out_an_inherited_formula_with_the_numbers_of_the_page() {
    let mut s = synthetic();
    let fields = run(&mut s, "shapedata.list", json!({"id": 21, "page": 1}));
    assert_eq!(fields["fields"][0]["formula"], json!("Sheet.22!PinX"), "shape data");
    let alt = run(&mut s, "shape.alt_text", json!({"id": 21, "page": 1}));
    assert_eq!(alt["title_formula"], json!("Sheet.22!PinX&\"\""), "alt text");
}

#[test]
fn the_names_of_an_instance_are_found_once_for_a_sheet_that_is_read() {
    let s = synthetic();
    let document = doc(&s);
    let sheet = SheetRef::Shape(ShapeRef::top(Owner::Page(1), 0).child(0));
    let res = Resolver::new(document);
    let outline = Outline::build(&res, &sheet, &sheetview::Options::default()).unwrap();
    let before = res.stats().member_maps;
    let (lines, _) = sheetview::read_lines(&res, &sheet, &outline, 0, MAX_LINES_PER_READ);
    let named = lines.lines.iter().flat_map(|line| line.cells.iter()).filter(|c| c.formula.contains("Sheet.2")).count();
    assert!(named >= 3, "the sheet holds several formulas that name members: {named}");
    assert_eq!(res.stats().member_maps - before, 1, "one walk of the instance's members for the whole read");
    assert!(res.resolve(&sheet, &CellAddr::direct("Width")).is_some(), "the sheet is the member's");
}
