//! **A save into a file writes what a shape of the file was given by a formula, and keeps the formula.** An org chart family hides a
//! member's outline (`NoFill`, `NoShow`, by a constant or by a formula of the group's picture flag) and colours a run of its name by `RGB(r,g,b)`; a save into the `.odg` refused both ("a section
//! that is not filled, not stroked or not shown", "a run's or a paragraph's cell that holds a formula"). The outline is written with its sets and a run's cell as the value
//! it shows; a formula the markup cannot say rides in DiaCraft's data on the shape's style, and the file read again gives it back.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, Row, Section, Shape, Text, TextPart, Value};

use crate::support::drawing::Drawing;
use crate::write::plan::write_core::{open, open_bytes, part, real};

/// A custom shape `C` of the file, 4 by 2 centimetres, whose outline is the rectangle of its frame: alone on the page, or the member of a group `G` beside a rectangle.
fn files() -> Vec<(&'static str, Drawing)> {
    let custom = r#"<draw:custom-shape draw:name="C" svg:x="2cm" svg:y="2cm" svg:width="4cm" svg:height="2cm"><text:p>Hello</text:p><draw:enhanced-geometry svg:viewBox="0 0 21600 21600" draw:type="non-primitive" draw:enhanced-path="M 0 0 L 21600 0 21600 21600 0 21600 Z N"/></draw:custom-shape>"#;
    vec![
        ("alone", Drawing::a4().page(custom)),
        (
            "in a group",
            Drawing::a4()
                .page(&format!(r#"<draw:g draw:name="G">{custom}<draw:rect svg:x="7cm" svg:y="2cm" svg:width="2cm" svg:height="2cm"/></draw:g>"#)),
        ),
    ]
}

/// The custom shape of `doc` (alone, or the first member of the group).
fn custom_of(doc: &Document) -> &Shape {
    let top = doc.pages.get(0).unwrap().shapes.get(0).unwrap();
    if top.children.is_empty() { top } else { top.children.get(0).unwrap() }
}

/// `doc` with its custom shape given `f`.
fn edited(doc: &Document, f: &dyn Fn(&mut Shape)) -> Document {
    let mut doc = doc.clone();
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    let top = Arc::make_mut(page.shapes.get_mut(0).unwrap());
    if top.children.is_empty() {
        f(top);
    } else {
        f(Arc::make_mut(top.children.get_mut(0).unwrap()));
    }
    doc
}

/// The cell `name` of the shape's first `Geometry` section.
fn flag(shape: &Shape, name: &str) -> Option<Cell> {
    shape.sheet.sections.iter().find(|s| s.name.as_str() == "Geometry").and_then(|s| s.cells.get(name).cloned())
}

/// Puts `cell` as `name` on the shape's first `Geometry` section.
fn set_flag(shape: &mut Shape, name: &str, cell: Cell) {
    let sheet = Arc::make_mut(&mut shape.sheet);
    let at = sheet.sections.iter().position(|s| s.name.as_str() == "Geometry").unwrap();
    Arc::make_mut(&mut sheet.sections[at]).cells.insert(CellName::new(name), cell);
}

/// **An outline of a shape of the file given a section that is not filled, or one not shown by a formula, is saved** (the families hide a member's outline): the path is written with
/// its set's flag, `NoFill` comes back as a constant, and a `NoShow` that a formula gives comes back with its formula and its value; a save of what was read is no edit. So for a shape alone and a
/// member of a group.
#[test]
fn an_outline_of_a_shape_of_the_file_that_is_not_filled_or_not_shown_by_a_formula_is_saved_and_keeps_the_formula() {
    for (what, d) in files() {
        let o = open(&d);
        // Not filled, by a constant.
        let unfilled = edited(&o.doc, &|s| set_flag(s, "NoFill", Cell::constant(Value::from_number(1.0).unwrap())));
        let saved = real(&unfilled, &o.bytes, &o.index).unwrap_or_else(|e| panic!("{what}, not filled: {e}"));
        let back = open_bytes(saved.bytes.clone());
        let read = custom_of(&back.doc);
        assert_eq!(flag(read, "NoFill").and_then(|c| c.value.as_ref()?.number()), Some(1.0), "{what}: not filled");
        let again = real(&back.doc, &saved.bytes, &back.index).unwrap_or_else(|e| panic!("{what}, not filled, saved again: {e}"));
        assert!(!again.edited, "{what}: what was read is saved as no edit");
        // Not shown, by a formula whose value is 1.
        let hidden = edited(&o.doc, &|s| set_flag(s, "NoShow", Cell::with_formula("IF(Width>0,1,0)", Some(Value::from_number(1.0).unwrap()))));
        let saved = real(&hidden, &o.bytes, &o.index).unwrap_or_else(|e| panic!("{what}, not shown: {e}"));
        let back = open_bytes(saved.bytes.clone());
        let cell = flag(custom_of(&back.doc), "NoShow").unwrap_or_else(|| panic!("{what}: no NoShow"));
        assert_eq!(
            (cell.formula.text(), cell.value.as_ref().and_then(|v| v.number())),
            (Some("IF(Width>0,1,0)"), Some(1.0)),
            "{what}: the formula and its value"
        );
    }
}

/// **A text of a shape of the file whose run's cell holds a formula is saved** (a family colours a name by `RGB(38,38,38)`): the run is written with the colour the formula gives, and the file
/// read again holds the new words, the formula of the cell, and a row of a formula that no character uses (it was refused as "a text format set on a shape that has no character to carry it").
#[test]
fn a_text_of_a_shape_of_the_file_whose_run_cell_holds_a_formula_is_saved_and_keeps_the_formula() {
    for (what, d) in files() {
        let o = open(&d);
        let changed = edited(&o.doc, &|s| {
            s.text = Some(Arc::new(Text { parts: vec![TextPart::Chars(Arc::from("Hello world"))], ..Text::default() }));
            let sheet = Arc::make_mut(&mut s.sheet);
            sheet.sections.retain(|x| x.name.as_str() != "Character");
            let mut chars = Section::new("Character", None);
            let mut row = Row { ix: Some(0), ..Row::default() };
            row.cells.insert(CellName::new("Color"), Cell::with_formula("RGB(38,38,38)", Some(Value::from_text("#262626"))));
            chars.rows.push(Arc::new(row));
            // A row no character uses, of a formula too: it rides with the rows, and is no loss.
            let mut unused = Row { ix: Some(1), ..Row::default() };
            unused.cells.insert(CellName::new("Size"), Cell::with_formula("1/4", Some(Value::from_number(0.25).unwrap())));
            chars.rows.push(Arc::new(unused));
            sheet.sections.push(Arc::new(chars));
        });
        let saved = real(&changed, &o.bytes, &o.index).unwrap_or_else(|e| panic!("{what}: {e}"));
        let content = part(&saved.bytes, "content.xml");
        assert!(content.contains("Hello world") && content.contains("#262626"), "{what}: the words and the colour the formula gives: {content}");
        let back = open_bytes(saved.bytes.clone());
        let read = custom_of(&back.doc);
        let words: String =
            read.text.as_ref().unwrap().parts.iter().filter_map(|p| if let TextPart::Chars(c) = p { Some(c.to_string()) } else { None }).collect();
        assert_eq!(words, "Hello world", "{what}");
        let color = read
            .sheet
            .sections
            .iter()
            .filter(|x| x.name.as_str() == "Character")
            .flat_map(|x| x.rows.iter())
            .find(|r| r.ix == Some(0))
            .and_then(|r| r.cells.get("Color").cloned())
            .unwrap_or_else(|| panic!("{what}: no colour"));
        assert_eq!(color.formula.text(), Some("RGB(38,38,38)"), "{what}: the formula of the run's colour");
        let unused = read
            .sheet
            .sections
            .iter()
            .filter(|x| x.name.as_str() == "Character")
            .flat_map(|x| x.rows.iter())
            .find(|r| r.ix == Some(1))
            .and_then(|r| r.cells.get("Size").cloned());
        assert_eq!(unused.and_then(|c| c.formula.text().map(str::to_owned)).as_deref(), Some("1/4"), "{what}: the row no character uses");
    }
}

/// The shape's `Character` row 0 with `Style` `style`, and the text a field of row 0 alone (an org chart name: `Fld` of `Sheet.<group>!Prop.Name`), whose `Field` row shows `words`.
fn field_text(s: &mut Shape, style: f64, words: &str) {
    s.text = Some(Arc::new(Text { parts: vec![TextPart::Cp(0), TextPart::Fld { ix: 0, text: Arc::from(words) }], ..Text::default() }));
    let sheet = Arc::make_mut(&mut s.sheet);
    sheet.sections.retain(|x| !matches!(x.name.as_str(), "Character" | "Field"));
    let mut chars = Section::new("Character", None);
    let mut row = Row { ix: Some(0), ..Row::default() };
    row.cells.insert(CellName::new("Style"), Cell::constant(Value::from_number(style).unwrap()));
    chars.rows.push(Arc::new(row));
    sheet.sections.push(Arc::new(chars));
    let mut field = Section::new("Field", None);
    let mut row = Row { ix: Some(0), ..Row::default() };
    row.cells.insert(CellName::new("Value"), Cell::constant(Value::from_text(words)).with_unit("STR"));
    row.cells.insert(CellName::new("Type"), Cell::constant(Value::from_number(0.0).unwrap()));
    field.rows.push(Arc::new(row));
    sheet.sections.push(Arc::new(field));
}

/// **A format of a text that is a field alone, changed while its words stay, is saved into the file** (the names are a field of the group's data, and a family sets their run's format):
/// the file read again holds the new format. (The save that refused the names of the real masters, "a text format set on a shape that has no character to carry it", is held by
/// `orgchart_files` on the masters: the text's rows ride whole in DiaCraft's data now, `own::shape_change`.)
#[test]
fn a_format_of_a_text_that_is_a_field_alone_is_saved_into_the_file() {
    for (what, d) in files() {
        let o = open(&d);
        // Written from the model, as Save As writes a chart: the field rides in DiaCraft's data.
        let first = edited(&o.doc, &|s| field_text(s, 0.0, "Ann Lee"));
        let saved =
            diacraft_odg::write_with(&first, None, &diacraft_odg::WriteOptions::default()).unwrap_or_else(|e| panic!("{what}, the field: {e}"));
        let back = open_bytes(saved.bytes.clone());
        let bold = edited(&back.doc, &|s| {
            let sheet = Arc::make_mut(&mut s.sheet);
            let at = sheet.sections.iter().position(|x| x.name.as_str() == "Character").unwrap();
            let section = Arc::make_mut(&mut sheet.sections[at]);
            let row = Arc::make_mut(section.rows.get_mut(0).unwrap());
            row.cells.insert(CellName::new("Style"), Cell::constant(Value::from_number(1.0).unwrap()));
        });
        let again = real(&bold, &saved.bytes, &back.index).unwrap_or_else(|e| panic!("{what}, the field made bold: {e}"));
        let read = open_bytes(again.bytes.clone());
        let style = custom_of(&read.doc)
            .sheet
            .sections
            .iter()
            .filter(|x| x.name.as_str() == "Character")
            .flat_map(|x| x.rows.iter())
            .find(|r| r.ix == Some(0))
            .and_then(|r| r.cells.get("Style").and_then(|c| c.value.as_ref()?.number()));
        assert_eq!(style, Some(1.0), "{what}: the field's run is bold");
    }
}

/// **A formula given to a turn or a flip the file's shape does not state is kept.** The reader gives a shape that is not turned or flipped no `Angle`, `FlipX` or `FlipY` cell, so the first formula
/// a person writes there is a cell only the model holds: the save keeps it as it keeps a formula written over a cell the file states, also when the value it gives is the one the shape had.
#[test]
fn a_formula_on_a_turn_or_a_flip_the_file_does_not_state_is_saved() {
    let formulas = [("Angle", "GUARD(0 deg)", 0.0), ("Angle", "ATAN2(1,1)", std::f64::consts::FRAC_PI_4), ("FlipX", "IF(Width>1,1,0)", 1.0)];
    let mut lost = Vec::new();
    for (what, d) in files() {
        for (name, formula, value) in formulas {
            let o = open(&d);
            assert!(custom_of(&o.doc).sheet.cell(name).is_none(), "{what}: the file states no {name}");
            let changed = edited(&o.doc, &|s| {
                let cell = Cell::with_formula(formula, Some(Value::from_number(value).unwrap()));
                Arc::make_mut(&mut s.sheet).cells.insert(CellName::new(name), cell);
            });
            let saved = real(&changed, &o.bytes, &o.index).unwrap_or_else(|e| panic!("{what}, {name}: {e}"));
            let back = open_bytes(saved.bytes.clone());
            let read = custom_of(&back.doc).sheet.cell(name).and_then(|c| c.formula.text().map(str::to_owned));
            if read.as_deref() != Some(formula) {
                lost.push(format!("{what}: {name} is {read:?} and not {formula}"));
            }
        }
    }
    assert!(lost.is_empty(), "formulas the save lost:\n{}", lost.join("\n"));
}
