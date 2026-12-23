//! A refusal of the writer for something of a shape names the page, the shape and, where one cell is the cause, the cell, so that a person can find it.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, Row, Section, TextPart, Value};

use crate::support::drawing::Drawing;
use crate::write::plan::write_core::{Open, open, real, shape_mut};

const FRAME: &str = r#"svg:x="1cm" svg:y="2cm" svg:width="4cm" svg:height="4cm""#;

/// A drawing whose second page holds `body`, so that the number of the page is told from the place of the first.
fn on_the_second_page(body: &str) -> Open {
    open(&Drawing::a4().page("").page(body))
}

fn id_of(doc: &Document, name: &str) -> u32 {
    doc.pages.get(1).unwrap().shapes.iter().find(|s| s.name.as_deref() == Some(name)).unwrap().id
}

/// The words of the refusal of the save of `doc`.
fn refusal(doc: &Document, o: &Open) -> String {
    let refused = real(doc, &o.bytes, &o.index).expect_err("the save is refused");
    assert_eq!(refused.class(), "write_unsupported", "{refused}");
    refused.to_string()
}

/// The first `Geometry` section of the shape `id`.
fn geometry(doc: &mut Document, id: u32) -> &mut Section {
    let sheet = Arc::make_mut(&mut shape_mut(doc, 1, id).sheet);
    Arc::make_mut(sheet.sections.iter_mut().find(|s| s.name.as_str() == "Geometry").unwrap())
}

fn flag(value: f64) -> Cell {
    Cell::constant(Value::from_number(value).unwrap())
}

fn path() -> String {
    format!(r#"<draw:path draw:name="p" {FRAME} svg:viewBox="0 0 1000 1000" svg:d="M 0 0 L 1000 0 L 1000 1000 Z"><text:p/></draw:path>"#)
}

#[test]
fn an_outline_row_a_path_does_not_hold_is_refused_naming_the_page_and_the_shape() {
    let o = on_the_second_page(&path());
    let p = id_of(&o.doc, "p");
    let mut doc = o.doc.clone();
    let section = geometry(&mut doc, p);
    let mut rows: Vec<Arc<Row>> = section.rows.iter().cloned().collect();
    Arc::make_mut(&mut rows[1]).row_type = Some(Arc::from("RelEllipticalArcTo"));
    section.rows.clear();
    rows.into_iter().for_each(|r| section.rows.push(r));
    let said = refusal(&doc, &o);
    assert!(said.contains("plain lines and curves") && said.ends_with(&format!("; it is shape {p} on page 2")), "{said}");
}

#[test]
fn a_line_that_is_not_drawn_on_a_path_is_refused_naming_the_cell() {
    let o = on_the_second_page(&path());
    let p = id_of(&o.doc, "p");
    let mut doc = o.doc.clone();
    geometry(&mut doc, p).cells.insert(CellName::new("NoLine"), flag(1.0));
    let said = refusal(&doc, &o);
    assert!(said.contains("has no line or is not shown"), "{said}");
    assert!(said.ends_with(&format!("; it is shape {p} on page 2, cell Geometry1.NoLine")), "{said}");
}

#[test]
fn a_hidden_section_of_a_custom_shape_is_refused_naming_the_cell() {
    let body = format!(
        r#"<draw:custom-shape draw:name="c" {FRAME}><text:p/><draw:enhanced-geometry svg:viewBox="0 0 21600 21600" draw:enhanced-path="M 0 0 L 21600 0 21600 21600 0 21600 Z N"/></draw:custom-shape>"#
    );
    let o = on_the_second_page(&body);
    let c = id_of(&o.doc, "c");
    let mut doc = o.doc.clone();
    let section = geometry(&mut doc, c);
    section.cells.insert(CellName::new("NoShow"), flag(1.0));
    let mut rows: Vec<Arc<Row>> = section.rows.iter().cloned().collect();
    Arc::make_mut(&mut rows[1]).cells.remove("X");
    section.rows.clear();
    rows.into_iter().for_each(|r| section.rows.push(r));
    let said = refusal(&doc, &o);
    assert!(said.contains("not filled, not stroked or not shown"), "{said}");
    assert!(said.ends_with(&format!("; it is shape {c} on page 2, cell Geometry1.NoShow")), "{said}");
}

#[test]
fn a_formula_with_no_value_in_a_run_is_refused_naming_the_cell() {
    let body = format!(
        r#"<draw:custom-shape draw:name="t" {FRAME}><text:p>abc</text:p><draw:enhanced-geometry svg:viewBox="0 0 21600 21600" draw:type="rectangle"/></draw:custom-shape>"#
    );
    let o = on_the_second_page(&body);
    let t = id_of(&o.doc, "t");
    let mut doc = o.doc.clone();
    let shape = shape_mut(&mut doc, 1, t);
    let text = shape.text.as_ref().expect("a shape with text");
    let mut parts = text.parts.clone();
    for part in &mut parts {
        if let TextPart::Chars(chars) = part {
            *part = TextPart::Chars(Arc::from(chars.replace("abc", "abd")));
        }
    }
    shape.text = Some(Arc::new(diacraft_doc::Text { parts, ..Default::default() }));
    let sheet = Arc::make_mut(&mut shape.sheet);
    sheet.sections.retain(|s| s.name.as_str() != "Character");
    let mut characters = Section::new("Character", None);
    let mut row = Row { ix: Some(0), ..Row::default() };
    row.cells.insert(CellName::new("Color"), Cell::with_formula("THEMEVAL()", None));
    characters.rows.push(Arc::new(row));
    sheet.sections.push(Arc::new(characters));
    let said = refusal(&doc, &o);
    assert!(said.contains("that holds a formula"), "{said}");
    assert!(said.ends_with(&format!("; it is shape {t} on page 2, cell Char.Color[1]")), "{said}");
}
