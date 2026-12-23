//! Style sheets that lack a name, and a drawing with no style sheet (item 6): a common style of an `.odg` has a name and every `.odg` has a root style, so
//! each is written under a name of its own and DiaCraft's document file says which names the sheet lacks.

use std::sync::Arc;

use diacraft_doc::root_text::{Scope, missing};
use diacraft_doc::{Cell, CellName, Document, Links, SharedVec, Sheet, Style, Value};
use diacraft_odg::package::Package;
use diacraft_odg::{Limits, WriteOptions, read, write_with};

use crate::write::model::document::model_write::blank;
use crate::write::plan::write_core::{open_bytes, real};

/// A style sheet with a cell of its own, on the root.
fn style(id: u32, name: Option<&str>, name_u: Option<&str>) -> Style {
    let mut sheet = Sheet { links: Links { line: Some(0), fill: Some(0), text: Some(0) }, ..Sheet::default() };
    sheet.cells.insert(CellName::new("LineWeight"), Cell::constant(Value::from_text(&format!("0.0{id}"))).with_unit("IN"));
    Style { id, name: name.map(Arc::from), name_u: name_u.map(Arc::from), sheet: Arc::new(sheet), ..Style::default() }
}

fn saved(doc: &Document) -> Vec<u8> {
    write_with(doc, None, &WriteOptions::default()).unwrap_or_else(|e| panic!("not saved: {e}")).bytes
}

fn read_back(bytes: &[u8]) -> Document {
    read(bytes, &Limits::default()).unwrap().0
}

/// What a style sheet is known by and holds.
fn told(doc: &Document) -> Vec<(u32, Option<String>, Option<String>, Sheet)> {
    let text = |name: &Option<Arc<str>>| name.as_deref().map(str::to_owned);
    doc.styles.iter().map(|s| (s.id, text(&s.name), text(&s.name_u), (*s.sheet).clone())).collect()
}

fn part(bytes: &[u8], name: &str) -> String {
    let package = Package::read(bytes, &Limits::default()).unwrap();
    String::from_utf8(package.part(name).unwrap().to_vec()).unwrap()
}

/// Puts the first shape of the page on the style sheet `id`.
fn put_shape_on(doc: &mut Document, id: u32) {
    let shape = Arc::make_mut(Arc::make_mut(doc.pages.get_mut(0).unwrap()).shapes.get_mut(0).unwrap());
    Arc::make_mut(&mut shape.sheet).links = Links { line: Some(id), fill: Some(id), text: Some(id) };
}

fn first_shape_links(doc: &Document) -> Links {
    doc.pages.get(0).unwrap().shapes.get(0).unwrap().sheet.links
}

/// A style sheet with its `NameU` alone, one with its `Name` alone, two with neither, one that has the name a sheet with neither is written under, one shown by a name longer than a file is given, and a
/// style on one with no name: all are read back as they were, with the shape on its style sheet.
#[test]
fn style_sheets_that_lack_a_name_are_read_back_as_they_were() {
    let long = "a long name ".repeat(200);
    let mut doc = blank(2);
    for s in [
        style(1, None, Some("My Box")),
        style(2, Some("My Line"), None),
        style(3, None, None),
        style(4, Some("Style_3"), Some("Style_3")),
        style(5, None, None),
        style(6, Some(&long), Some("Short")),
        style(9, None, None),
    ] {
        doc.styles.push(Arc::new(s));
    }
    Arc::make_mut(&mut Arc::make_mut(doc.styles.get_mut(4).unwrap()).sheet).links = Links { line: Some(3), fill: Some(3), text: Some(3) };
    put_shape_on(&mut doc, 9);
    let wanted = told(&doc);
    let opened = open_bytes(saved(&doc));
    assert_eq!(told(&opened.doc), wanted, "read back");
    assert_eq!(first_shape_links(&opened.doc), first_shape_links(&doc), "the shape is on its style sheet");
    let entries = part(&opened.bytes, "DiaCraft/document.xml");
    for entry in [
        r#"<diacraft:style name="My_20_Box" name-u="My Box" gone="name">"#,
        r#"<diacraft:style name="My_20_Line" gone="name-u">"#,
        r#"<diacraft:style name="Style_3" gone="name-u name">"#,
        r#"<diacraft:style name="Style_3_2" name-u="Style_3">"#,
        r#"<diacraft:style name="Style_7" id="9" gone="name-u name">"#,
    ] {
        assert!(entries.contains(entry), "{entry} is not in {}", entries.replace(&long, "..."));
    }
    assert!(!part(&opened.bytes, "styles.xml").contains("a long name"), "the long name is in DiaCraft's data alone");
    // Saved again with no change, from the model read, and after an edit of a shape.
    let untouched = real(&opened.doc, &opened.bytes, &opened.index).unwrap();
    assert!(!untouched.edited && untouched.bytes == opened.bytes, "a save with no change is no edit");
    assert_eq!(told(&read_back(&saved(&opened.doc))), wanted, "written again from the model read");
    let mut moved = opened.doc.clone();
    let shape = Arc::make_mut(Arc::make_mut(moved.pages.get_mut(0).unwrap()).shapes.get_mut(0).unwrap());
    Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new("PinX"), Cell::constant(Value::from_text("2.5")).with_unit("IN"));
    let after = real(&moved, &opened.bytes, &opened.index).unwrap();
    assert!(after.edited, "the shape moved");
    assert_eq!(told(&read_back(&after.bytes)), wanted, "after an edit");
}

/// The root style with one of its names, with neither, and with others than the reader gives it.
#[test]
fn a_root_style_that_lacks_a_name_is_read_back_as_it_was() {
    for (name, name_u) in [(None, Some("No Style")), (Some("Normal"), None), (None, None), (Some("Ohne"), Some("Base")), (None, Some("Base"))] {
        let mut doc = blank(1);
        let root = Arc::make_mut(doc.styles.get_mut(0).unwrap());
        (root.name, root.name_u) = (name.map(Arc::from), name_u.map(Arc::from));
        let opened = open_bytes(saved(&doc));
        assert_eq!(told(&opened.doc), told(&doc), "{name:?} {name_u:?}");
        assert_eq!(told(&read_back(&saved(&opened.doc))), told(&doc), "{name:?} {name_u:?}: written again");
    }
}

/// A drawing with no style sheet is written with a root that says what the program assumes of a text and nothing of a look: a shape reads through it what it read without one, here and in another program.
/// A save of the same drawing into the file made is no refusal.
#[test]
fn a_drawing_with_no_style_sheet_is_written_with_a_root_of_what_the_program_assumes() {
    let mut doc = blank(2);
    doc.styles = SharedVec::from_vec(Vec::new());
    let opened = open_bytes(saved(&doc));
    let root = opened.doc.styles.get(0).unwrap();
    assert_eq!((opened.doc.styles.len(), root.id), (1, 0));
    assert_eq!((root.name.as_deref(), root.name_u.as_deref()), (Some("No Style"), Some("No Style")));
    assert!(missing(root, Scope::Whole).is_empty(), "{:?}", root.sheet);
    assert!(root.sheet.cell("LineWeight").is_none() && root.sheet.cell("FillForegnd").is_none(), "{:?}", root.sheet);
    let again = real(&doc, &opened.bytes, &opened.index);
    assert!(again.is_ok(), "the drawing it was made from is saved into it: {:?}", again.err());
    assert_eq!(told(&read_back(&again.unwrap().bytes)).len(), 1);
    assert_eq!(told(&read_back(&saved(&opened.doc))), told(&opened.doc), "written again from the model read");
}
