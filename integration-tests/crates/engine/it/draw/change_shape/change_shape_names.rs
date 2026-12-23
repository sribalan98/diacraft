//! Change Shape and the `<name>.<id>!` reference (a shape whose name repeats at its level, by that name and its `ID`): the formula that reached the
//! changed shape so reaches it still, by its new `ID` and name.

use std::sync::Arc;

use diacraft_doc::{CellAddr, FormulaSlot, Owner, RowKey};
use diacraft_engine::Session;
use serde_json::json;

use crate::draw::shapes::edit::{doc, drop_shape, id_of, num};
use crate::{blank_session, check_session, run};

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1.0e-6
}

fn set(s: &mut Session, page: u32, id: u32, cell: &str, formula: &str) {
    run(s, "sheet.set_cell", json!({"page": page, "id": id, "cell": cell, "formula": formula}));
}

/// The formula of a cell directly under shape `id` of page `page`, if it holds one of its own.
fn formula(s: &Session, page: u32, id: u32, cell: &str) -> Option<String> {
    let d = doc(s);
    match &d.shape(&d.find_shape(Owner::Page(page), id)?)?.sheet.cell(cell)?.formula {
        FormulaSlot::Local(f) => Some(f.source.to_string()),
        _ => None,
    }
}

/// Gives the top-level shape `id` of page 1 the `Name` and `NameU` `name`, as a file may: two shapes of one name.
fn rename(s: &mut Session, id: u32, name: &str) {
    s.edit("test: name", |d| {
        let page = Arc::make_mut(d.pages.get_mut(0).unwrap());
        let at = page.shapes.iter().position(|x| x.id == id).unwrap();
        let shape = Arc::make_mut(page.shapes.get_mut(at).unwrap());
        shape.name = Some(Arc::from(name));
        shape.name_u = Some(Arc::from(name));
        Ok(())
    })
    .unwrap();
}

/// Two shapes named `name` and a diamond that reads them; returns (the second's `ID`, the diamond's).
fn two_named(s: &mut Session, name: &str) -> (u32, u32) {
    let first = drop_shape(s, "rectangle", 2.0, 2.0);
    let second = drop_shape(s, "rectangle", 6.0, 2.0);
    rename(s, first, name);
    rename(s, second, name);
    set(s, 1, second, "Width", "3");
    (second, drop_shape(s, "diamond", 4.0, 6.0))
}

#[test]
fn a_name_and_id_reference_follows_the_shape_it_reached() {
    let mut s = blank_session();
    let (second, diamond) = two_named(&mut s, "Door");
    set(&mut s, 1, diamond, "Width", &format!("Door.{second}!Width"));
    set(&mut s, 1, diamond, "Height", &format!("Pages[Page-1]!Door.{second}!Height+Door!Width*0"));
    run(&mut s, "page.add", json!({"name": "Two"}));
    let away = id_of(&run(&mut s, "shape.drop", json!({"master": "rectangle", "page": 2, "x": 3.0, "y": 3.0})));
    set(&mut s, 2, away, "Width", &format!("Pages[Page-1]!Door.{second}!Width"));
    let r = run(&mut s, "shape.change", json!({"ids": [second], "master": "ellipse"}));
    let new = u32::try_from(r["renumbered"][0]["now"].as_u64().unwrap()).unwrap();
    // A name a person gave stays; the `ID` is the new one. `Door!` reaches the first Door, which did not change.
    assert_eq!(formula(&s, 1, diamond, "Width"), Some(format!("Door.{new}!Width")));
    assert_eq!(formula(&s, 1, diamond, "Height"), Some(format!("Pages[Page-1]!Door.{new}!Height+Door!Width*0")));
    // A formula of another page becomes its value.
    assert_eq!(formula(&s, 2, away, "Width"), None);
    set(&mut s, 1, new, "Width", "2.5");
    assert!(near(num(doc(&s), diamond, "Width"), 2.5), "the diamond follows the new shape: {}", num(doc(&s), diamond, "Width"));
    check_session(&s).unwrap();
}

#[test]
fn a_name_and_id_reference_to_a_shape_that_takes_a_new_name_names_that_name() {
    let mut s = blank_session();
    // The master's own name, repeated: an automatic name, which Change Shape gives again for the new master.
    let (second, diamond) = two_named(&mut s, "Rectangle");
    set(&mut s, 1, diamond, "Width", &format!("Rectangle.{second}!Width"));
    let r = run(&mut s, "shape.change", json!({"ids": [second], "master": "ellipse"}));
    let new = u32::try_from(r["renumbered"][0]["now"].as_u64().unwrap()).unwrap();
    assert_eq!(formula(&s, 1, diamond, "Width"), Some("Ellipse!Width".to_owned()));
    set(&mut s, 1, new, "Width", "2.5");
    assert!(near(num(doc(&s), diamond, "Width"), 2.5), "{}", num(doc(&s), diamond, "Width"));
    check_session(&s).unwrap();
}

/// Changes shape `id` to an ellipse: the `ID` it takes.
fn changed(s: &mut Session, id: u32) -> u32 {
    let r = run(s, "shape.change", json!({"ids": [id], "master": "ellipse"}));
    u32::try_from(r["renumbered"][0]["now"].as_u64().unwrap()).unwrap()
}

/// Whether `reader`'s `Width` follows a `Width` written to shape `read`.
#[track_caller]
fn follows(s: &mut Session, reader: u32, read: u32, width: f64) {
    set(s, 1, read, "Width", &width.to_string());
    assert!(near(num(doc(s), reader, "Width"), width), "shape {reader} reads {}, not shape {read}", num(doc(s), reader, "Width"));
}

#[test]
fn a_new_name_and_id_that_another_shape_holds_as_its_whole_name_is_written_by_id() {
    // The whole name is read first, so `Door.<new ID>!` would read the shape that is named so.
    let mut s = blank_session();
    let (second, diamond) = two_named(&mut s, "Door");
    let gate = drop_shape(&mut s, "rectangle", 8.0, 6.0);
    let new = gate + 1;
    rename(&mut s, gate, &format!("Door.{new}"));
    set(&mut s, 1, diamond, "Width", &format!("Door.{second}!Width"));
    assert_eq!(changed(&mut s, second), new, "the next ID free");
    assert_eq!(formula(&s, 1, diamond, "Width"), Some(format!("Sheet.{new}!Width")));
    follows(&mut s, diamond, new, 2.5);
    check_session(&s).unwrap();
}

#[test]
fn a_reference_that_reads_another_shape_by_its_whole_name_stays_when_the_shape_of_that_name_and_id_changes() {
    let mut s = blank_session();
    let (second, diamond) = two_named(&mut s, "Door");
    let named = drop_shape(&mut s, "rectangle", 8.0, 6.0);
    rename(&mut s, named, &format!("Door.{second}"));
    set(&mut s, 1, diamond, "Width", &format!("Door.{second}!Width"));
    changed(&mut s, second);
    assert_eq!(formula(&s, 1, diamond, "Width"), Some(format!("Door.{second}!Width")));
    follows(&mut s, diamond, named, 2.5);
    check_session(&s).unwrap();
}

#[test]
fn a_reference_to_a_changed_shape_by_its_whole_name_stays_whatever_its_id() {
    let mut s = blank_session();
    let (second, diamond) = two_named(&mut s, "Door");
    // A name a person gave, ending in a number that is not the shape's `ID`: the change keeps it.
    rename(&mut s, second, "Gate.99");
    set(&mut s, 1, diamond, "Width", "Gate.99!Width");
    let new = changed(&mut s, second);
    assert_eq!(formula(&s, 1, diamond, "Width"), Some("Gate.99!Width".to_owned()));
    follows(&mut s, diamond, new, 2.5);
    check_session(&s).unwrap();
}

#[test]
fn a_new_automatic_name_that_an_earlier_shape_holds_is_written_by_id() {
    let mut s = blank_session();
    let plain = drop_shape(&mut s, "rectangle", 2.0, 8.0);
    rename(&mut s, plain, "Ellipse");
    let numbered = drop_shape(&mut s, "rectangle", 4.0, 8.0);
    rename(&mut s, numbered, "Ellipse.6");
    let (second, diamond) = two_named(&mut s, "Rectangle");
    set(&mut s, 1, diamond, "Width", &format!("Rectangle.{second}!Width"));
    let new = changed(&mut s, second);
    let name = doc(&s).shape(&doc(&s).find_shape(Owner::Page(1), new).unwrap()).unwrap().name_u.clone();
    assert_eq!((new, name.as_deref()), (6, Some("Ellipse.6")), "the changed shape takes a name an earlier shape holds");
    assert_eq!(formula(&s, 1, diamond, "Width"), Some("Sheet.6!Width".to_owned()));
    follows(&mut s, diamond, new, 2.5);
    check_session(&s).unwrap();
}

#[test]
fn a_shape_data_formula_that_names_the_shape_by_name_and_id_follows_it_too() {
    let mut s = blank_session();
    let (second, _) = two_named(&mut s, "Door");
    let other = drop_shape(&mut s, "rectangle", 8.0, 6.0);
    let addr = CellAddr::in_row("Property", None, RowKey::name("Reads"), "Value");
    s.edit("test: data", |d| {
        let sheet = diacraft_doc::SheetRef::Shape(d.find_shape(Owner::Page(1), other).unwrap());
        let cell = diacraft_doc::Cell::with_formula(&format!("Door.{second}!Width"), Some(diacraft_doc::Value::from_text("3")));
        d.write_cell(&sheet, &addr, diacraft_doc::CellEdit::Cell(cell), diacraft_doc::WriteOrigin::Drawing).unwrap();
        Ok(())
    })
    .unwrap();
    let r = run(&mut s, "shape.change", json!({"ids": [second, other], "master": "ellipse"}));
    let new = u32::try_from(r["renumbered"][0]["now"].as_u64().unwrap()).unwrap();
    let moved = u32::try_from(r["renumbered"][1]["now"].as_u64().unwrap()).unwrap();
    let d = doc(&s);
    let sheet = &d.shape(&d.find_shape(Owner::Page(1), moved).unwrap()).unwrap().sheet;
    let held =
        sheet.sections.iter().filter(|x| x.name.as_str() == "Property").flat_map(|x| x.rows.iter()).find(|r| r.name.as_deref() == Some("Reads"));
    let source = held.and_then(|r| r.cells.get("Value")).and_then(|c| c.formula.text().map(str::to_owned));
    assert_eq!(source, Some(format!("Door.{new}!Width")));
    check_session(&s).unwrap();
}

#[test]
fn a_name_with_a_point_and_an_id_follows_the_shape_that_takes_a_new_id() {
    // The segments of a qualifier, joined by points, are the name, so `Big disc.v2.<ID>` is the name "Big disc.v2" and the `ID`, whether it was typed quoted or bare.
    let mut s = blank_session();
    let (second, diamond) = two_named(&mut s, "Big disc.v2");
    set(&mut s, 1, diamond, "Width", &format!("='Big disc.v2.{second}'!Width"));
    assert_eq!(formula(&s, 1, diamond, "Width"), Some(format!("Big disc.v2.{second}!Width")), "the quotes were not needed");
    let new = changed(&mut s, second);
    assert_eq!(formula(&s, 1, diamond, "Width"), Some(format!("Big disc.v2.{new}!Width")));
    follows(&mut s, diamond, new, 2.5);
    check_session(&s).unwrap();
}

#[test]
fn a_quoted_name_with_a_point_and_an_id_keeps_its_quotes_when_the_shape_takes_a_new_id() {
    // A name with a character a bare name may not hold keeps its quotes, and the number after the point goes inside them.
    let mut s = blank_session();
    let (second, diamond) = two_named(&mut s, "Big-disc.v2");
    set(&mut s, 1, diamond, "Width", &format!("='Big-disc.v2.{second}'!Width"));
    let new = changed(&mut s, second);
    assert_eq!(formula(&s, 1, diamond, "Width"), Some(format!("'Big-disc.v2.{new}'!Width")));
    follows(&mut s, diamond, new, 2.5);
    check_session(&s).unwrap();
}

#[test]
fn a_name_with_points_that_changes_with_the_shape_is_named_by_its_new_name() {
    // A name that ends in the shape's own `ID` is the automatic one, which Change Shape gives again. `Big disc.v2.<ID>` is a whole name of three parts here.
    let mut s = blank_session();
    let first = drop_shape(&mut s, "rectangle", 2.0, 2.0);
    let diamond = drop_shape(&mut s, "diamond", 4.0, 6.0);
    rename(&mut s, first, &format!("Big disc.v2.{first}"));
    set(&mut s, 1, diamond, "Width", &format!("Big disc.v2.{first}!Width"));
    let new = changed(&mut s, first);
    assert_eq!(formula(&s, 1, diamond, "Width"), Some("Ellipse!Width".to_owned()));
    follows(&mut s, diamond, new, 2.5);
    check_session(&s).unwrap();
}
