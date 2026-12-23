//! A drawing whose list of style sheets has no root is saved as an `.odg`: a `.diacraft` file may hold no style sheet at all, or a list with no style sheet of the `ID` 0, and a file read again always has a
//! root. The drawing comes back with its shapes and its own style sheets as they were, and is saved again into the file after an edit.

use std::collections::BTreeMap;
use std::sync::Arc;

use diacraft_doc::{Document, Shape, SharedVec, Style, TextPart};
use diacraft_engine::Session;
use diacraft_testkit::package::{PageSpec, VsdxBuilder};
use serde_json::{Value, json};

use crate::io::formats::odgfile::odg_file::found_by_the_check;
use crate::run;
use crate::support::native_common::{Dir, opened};

/// A rectangle with a fill, a line and a text of its own, whose links are `links` (attributes of the shape as a VSDX file writes them, or none).
fn rect(id: u32, x: f64, links: &str) -> String {
    format!(
        concat!(
            r##"<Shape ID="{id}" Name="Bed {id}" NameU="Bed {id}" Type="Shape"{links}><Cell N="PinX" V="{x}"/><Cell N="PinY" V="2"/><Cell N="Width" V="2"/><Cell N="Height" V="1"/>"##,
            r##"<Cell N="LocPinX" V="1"/><Cell N="LocPinY" V="0.5"/><Cell N="Angle" V="0"/><Cell N="FillForegnd" V="#38543B"/><Cell N="FillPattern" V="1"/><Cell N="LinePattern" V="0"/>"##,
            r##"<Section N="Character"><Row IX="0"><Cell N="Size" V="0.25"/><Cell N="Color" V="#FBF8EE"/></Row></Section>"##,
            r##"<Section N="Geometry" IX="0"><Row T="MoveTo" IX="1"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row><Row T="LineTo" IX="2"><Cell N="X" V="2"/><Cell N="Y" V="0"/></Row>"##,
            r##"<Row T="LineTo" IX="3"><Cell N="X" V="2"/><Cell N="Y" V="1"/></Row><Row T="LineTo" IX="4"><Cell N="X" V="0"/><Cell N="Y" V="1"/></Row>"##,
            r##"<Row T="LineTo" IX="5"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row></Section><Text>Bed {id}</Text></Shape>"##
        ),
        id = id,
        x = x,
        links = links
    )
}

/// A `.diacraft` file of a page of `shapes` whose list of style sheets is `styles`.
fn diacraft_with(styles: Vec<Arc<Style>>, shapes: &str) -> Vec<u8> {
    let page = PageSpec::new(1, "Garden").sheet(r#"<Cell N="PageWidth" V="11"/><Cell N="PageHeight" V="8.5"/>"#).shapes(shapes);
    let (mut doc, _) = diacraft_vsdx::read(&VsdxBuilder::new().page(page).build(), &diacraft_vsdx::Limits::default()).unwrap();
    doc.styles = SharedVec::from_vec(styles);
    diacraft_native::write(&doc, &diacraft_native::State::default(), None, &diacraft_native::WriteOptions::default()).unwrap().bytes
}

/// A style sheet of the `ID` `id` that gives a line of `weight` inches, on the root.
fn style(id: u32, name: &str, weight: &str) -> Arc<Style> {
    let mut made = Style { id, name: Some(Arc::from(name)), name_u: Some(Arc::from(name)), ..Style::default() };
    let sheet = Arc::make_mut(&mut made.sheet);
    sheet.links = diacraft_doc::Links { line: Some(0), fill: Some(0), text: Some(0) };
    sheet.cells.insert(diacraft_doc::CellName::new("LineWeight"), diacraft_doc::Cell::constant(diacraft_doc::Value::from_text(weight)));
    Arc::new(made)
}

fn save_as(s: &mut Session, dir: &Dir, name: &str) -> Value {
    s.execute("file.save_as", &json!({ "path": dir.path(name) })).unwrap_or_else(|e| panic!("{name}: {e}"))
}

/// The characters of the text of a shape.
fn words(shape: &Shape) -> String {
    let parts = shape.text.as_ref().map(|text| text.parts.as_slice()).unwrap_or_default();
    parts.iter().filter_map(|part| if let TextPart::Chars(chars) = part { Some(&**chars) } else { None }).collect()
}

/// What a shape says of itself: its words, and the numbers of its place, its size, its fill and its line. A shape with no angle is not turned.
fn look(shape: &Shape) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for name in ["PinX", "PinY", "Width", "Height", "LocPinX", "LocPinY", "Angle", "FillPattern", "LinePattern"] {
        let absent = if name == "Angle" { 0.0 } else { f64::NAN };
        let number = shape.sheet.cell(name).and_then(|cell| cell.value.as_ref()).and_then(diacraft_doc::Value::number).unwrap_or(absent);
        out.insert(name.to_owned(), format!("{number:.4}"));
    }
    let fill = shape.sheet.cell("FillForegnd").and_then(|cell| cell.value.as_ref()).map(|value| value.text().to_ascii_lowercase());
    out.insert("FillForegnd".to_owned(), fill.unwrap_or_default());
    out.insert("Text".to_owned(), words(shape));
    out
}

fn looks(doc: &Document) -> Vec<BTreeMap<String, String>> {
    doc.pages.get(0).unwrap().shapes.iter().map(|shape| look(shape)).collect()
}

fn style_ids(doc: &Document) -> Vec<u32> {
    doc.styles.iter().map(|style| style.id).collect()
}

/// The classes of what the check after a save found to differ, which it must have looked for.
#[track_caller]
fn found(saved: &Value) -> Vec<String> {
    assert_eq!(saved["checked"]["done"], true, "{}", saved["checked"]);
    saved["checked"]["classes"].as_array().unwrap().iter().filter_map(|class| class["class"].as_str()).map(str::to_owned).collect()
}

#[test]
fn a_drawing_with_no_style_sheet_is_saved_as_an_odg_and_saved_again_after_an_edit() {
    let dir = Dir::new();
    let mut s = opened(&dir.write("a.diacraft", &diacraft_with(Vec::new(), &format!("{}{}", rect(1, 2.0, ""), rect(2, 6.0, "")))));
    let first = s.document().unwrap().clone();
    assert!(first.styles.is_empty(), "the drawing holds no style sheet at all");
    let saved = save_as(&mut s, &dir, "a.odg");
    assert_eq!(found(&saved), Vec::<String>::new(), "the root the file gains is no difference: {}", saved["checked"]);
    let back = opened(&dir.path("a.odg"));
    assert_eq!(looks(back.document().unwrap()), looks(&first), "the shapes are as they were");
    // The session that saved it still holds no style sheet, and saves an edit into the file.
    run(&mut s, "shape.move", json!({ "ids": [1], "dx": 0.5, "dy": 0.0 }));
    let again = run(&mut s, "file.save", json!({}));
    assert_eq!((again["edited"].as_bool(), found(&again)), (Some(true), Vec::new()), "{again}");
    let second = opened(&dir.path("a.odg"));
    assert_eq!(looks(second.document().unwrap()), looks(s.document().unwrap()));
    assert_ne!(looks(second.document().unwrap()), looks(&first), "the edit is in the file");
    // And a save with nothing changed since is no edit.
    let last = run(&mut s, "file.save", json!({}));
    assert_eq!(last["edited"], false, "{last}");
}

/// A session of its own opens the `.odg`, which has a root now, edits it and saves it.
#[test]
fn the_odg_of_a_drawing_with_no_style_sheet_is_opened_edited_and_saved_by_another_session() {
    let dir = Dir::new();
    let mut s = opened(&dir.write("a.diacraft", &diacraft_with(Vec::new(), &rect(1, 2.0, ""))));
    save_as(&mut s, &dir, "a.odg");
    let mut t = opened(&dir.path("a.odg"));
    assert_eq!(style_ids(t.document().unwrap()), [0]);
    run(&mut t, "shape.move", json!({ "ids": [1], "dx": 0.0, "dy": 1.0 }));
    let saved = run(&mut t, "file.save", json!({}));
    assert_eq!(found(&saved), Vec::<String>::new(), "{}", saved["checked"]);
    assert_eq!(looks(opened(&dir.path("a.odg")).document().unwrap()), looks(t.document().unwrap()));
}

#[test]
fn a_drawing_whose_style_sheets_have_no_root_keeps_them_in_an_odg_and_saves_an_edit_into_it() {
    let dir = Dir::new();
    let shapes =
        format!("{}{}", rect(1, 2.0, r#" LineStyle="3" FillStyle="3" TextStyle="3""#), rect(2, 6.0, r#" LineStyle="8" FillStyle="8" TextStyle="8""#));
    let styles = vec![style(3, "Path", "0.02"), style(8, "Bed", "0.04")];
    let mut s = opened(&dir.write("a.diacraft", &diacraft_with(styles, &shapes)));
    let first = s.document().unwrap().clone();
    assert_eq!(style_ids(&first), [3, 8], "the list has no style sheet of the ID 0");
    let saved = save_as(&mut s, &dir, "a.odg");
    assert_eq!(found(&saved), Vec::<String>::new(), "{}{}", saved["checked"], found_by_the_check(&s, &saved));
    let back = opened(&dir.path("a.odg"));
    let back = back.document().unwrap();
    assert_eq!(style_ids(back), [0, 3, 8]);
    assert_eq!(back.styles.iter().skip(1).map(|kept| kept.sheet.cell("LineWeight").cloned()).collect::<Vec<_>>(), {
        first.styles.iter().map(|kept| kept.sheet.cell("LineWeight").cloned()).collect::<Vec<_>>()
    });
    assert_eq!(looks(back), looks(&first));
    run(&mut s, "shape.move", json!({ "ids": [2], "dx": 0.5, "dy": 0.0 }));
    let again = run(&mut s, "file.save", json!({}));
    assert_eq!((again["edited"].as_bool(), found(&again)), (Some(true), Vec::new()), "{again}");
}
