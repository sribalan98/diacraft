//! The Org Chart's own swaps keep a position's `ID` and give an automatic name again for the new master:
//! a formula that names the position by name follows the new name, as Change Shape's does.

use diacraft_doc::{CellAddr, FormulaSlot, Owner, RowKey, Value};
use diacraft_engine::Session;
use serde_json::json;

use crate::draw::shapes::edit::{doc, id_of, num};
use crate::{check_session, run};

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1.0e-6
}

fn us() -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({"units": "us"}));
    s
}

fn put_master(s: &mut Session, page: u32, master: &str, x: f64, y: f64) -> u32 {
    id_of(&run(s, "shape.drop", json!({"master": master, "page": page, "x": x, "y": y})))
}

fn set(s: &mut Session, page: u32, id: u32, cell: &str, formula: &str) {
    run(s, "sheet.set_cell", json!({"page": page, "id": id, "cell": cell, "formula": formula}));
}

fn formula(s: &Session, page: u32, id: u32, cell: &str) -> Option<String> {
    let d = doc(s);
    match &d.shape(&d.find_shape(Owner::Page(page), id)?)?.sheet.cell(cell)?.formula {
        FormulaSlot::Local(f) => Some(f.source.to_string()),
        _ => None,
    }
}

fn name_of(s: &Session, id: u32) -> String {
    let d = doc(s);
    d.shape(&d.find_shape(Owner::Page(1), id).unwrap()).unwrap().name.as_deref().unwrap().to_owned()
}

/// A name before a `!`, as a person may write any name: in single quotes.
fn quoted(name: &str) -> String {
    format!("'{name}'")
}

#[test]
fn change_position_type_renames_the_position_and_the_formulas_that_named_it_follow() {
    let mut s = us();
    let boss = put_master(&mut s, 1, "orgchart.manager", 4.0, 6.0);
    assert_eq!(name_of(&s, boss), "Manager");
    let reader = put_master(&mut s, 1, "rectangle", 9.0, 2.0);
    set(&mut s, 1, reader, "Width", "Manager!Width");
    set(&mut s, 1, reader, "Height", "Pages[Page-1]!Manager!Height");
    run(&mut s, "page.add", json!({"name": "Two"}));
    let away = put_master(&mut s, 2, "rectangle", 3.0, 3.0);
    set(&mut s, 2, away, "Width", "Pages[Page-1]!Manager!Width");
    s.edit("test: data", |d| {
        let sheet = diacraft_doc::SheetRef::Shape(d.find_shape(Owner::Page(1), boss).unwrap());
        let cell = diacraft_doc::Cell::with_formula("Manager!Width", Some(Value::from_text("1")));
        let addr = CellAddr::in_row("Property", None, RowKey::name("Reads"), "Value");
        d.write_cell(&sheet, &addr, diacraft_doc::CellEdit::Cell(cell), diacraft_doc::WriteOrigin::Drawing).unwrap();
        Ok(())
    })
    .unwrap();
    run(&mut s, "shape.run_action", json!({"id": boss, "page": 1, "row": "Assistant"}));
    let now = name_of(&s, boss);
    assert_eq!(now, "Assistant", "the automatic name is given again for the new kind");
    assert_eq!(formula(&s, 1, reader, "Width"), Some("Assistant!Width".to_owned()));
    assert_eq!(formula(&s, 1, reader, "Height"), Some("Pages[Page-1]!Assistant!Height".to_owned()));
    // The position keeps its `ID`, so a formula of another page still reaches it, by the new name.
    assert_eq!(formula(&s, 2, away, "Width"), Some("Pages[Page-1]!Assistant!Width".to_owned()));
    let d = doc(&s);
    let sheet = &d.shape(&d.find_shape(Owner::Page(1), boss).unwrap()).unwrap().sheet;
    let held =
        sheet.sections.iter().filter(|x| x.name.as_str() == "Property").flat_map(|x| x.rows.iter()).find(|r| r.name.as_deref() == Some("Reads"));
    assert_eq!(
        held.and_then(|r| r.cells.get("Value")).and_then(|c| c.formula.text().map(str::to_owned)),
        Some("Assistant!Width".to_owned()),
        "its own data row"
    );
    set(&mut s, 1, boss, "Width", "2.5");
    assert!(near(num(doc(&s), reader, "Width"), 2.5), "the reader follows: {}", num(doc(&s), reader, "Width"));
    check_session(&s).unwrap();
}

#[test]
fn a_family_switch_that_gives_a_position_another_name_takes_its_formulas_with_it() {
    let mut s = us();
    let first = put_master(&mut s, 1, "orgchart.manager", 2.0, 5.0);
    let second = put_master(&mut s, 1, "orgchart.manager", 7.0, 5.0);
    let was = name_of(&s, second);
    assert_eq!(was, format!("Manager.{second}"));
    run(&mut s, "shape.delete", json!({"ids": [first]}));
    let reader = put_master(&mut s, 1, "rectangle", 4.0, 1.0);
    set(&mut s, 1, reader, "Width", &format!("{}!Width", quoted(&was)));
    run(&mut s, "orgchart.change_family", json!({"family": "shaded", "layout": false}));
    let now = name_of(&s, second);
    assert_ne!(now, was, "the switch gives the plain name again, the first Manager being gone");
    let got = formula(&s, 1, reader, "Width").unwrap();
    assert!(got == format!("{now}!Width") || got == format!("{}!Width", quoted(&now)), "{got} for a position now named {now}");
    set(&mut s, 1, second, "Width", "2.75");
    assert!(near(num(doc(&s), reader, "Width"), 2.75), "the reader follows: {}", num(doc(&s), reader, "Width"));
    check_session(&s).unwrap();
}
