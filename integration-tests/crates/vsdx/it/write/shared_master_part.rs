//! A save into a file whose masters index names one part for two masters: what an edit to one of them does to the other.

use diacraft_doc::{CellAddr, CellEdit, Document, Owner, ShapeRef, SheetRef, Value, WriteOrigin};
use diacraft_testkit::package::{CT_DRAWING, CT_MASTER, CT_MASTERS, CT_PAGE, CT_PAGES, DIR, NS_2012, NS_R, Pkg, VIS, cell, shape};
use diacraft_vsdx::{OriginalBytes, WriteError, WriteOptions, write_with};

use crate::{direct, read_ok};

/// A drawing of one empty page and two masters whose relationships lead to one part, which holds a shape 1 wide and 1 high.
fn two_masters_on_one_part() -> Vec<u8> {
    let root = |name: &str, inner: &str| format!("<{name} xmlns=\"{NS_2012}\" xmlns:r=\"{NS_R}\" xml:space=\"preserve\">{inner}</{name}>");
    let master = |id: u32| format!("<Master ID=\"{id}\" Name=\"M{id}\" NameU=\"M{id}\"><Rel r:id=\"rId{id}\"/></Master>");
    let square = shape(5, &format!("{}{}", cell("Width", "1"), cell("Height", "1")));
    let (document, pages, masters) = (format!("{DIR}/document.xml"), format!("{DIR}/pages/pages.xml"), format!("{DIR}/masters/masters.xml"));
    Pkg::new()
        .default_type("rels", "application/vnd.openxmlformats-package.relationships+xml")
        .default_type("xml", "application/xml")
        .part(&document, CT_DRAWING, root("VisioDocument", "<StyleSheets><StyleSheet ID=\"0\" NameU=\"No Style\"/></StyleSheets>"))
        .rel("/", "rId1", &format!("{VIS}document"), &document)
        .part(&pages, CT_PAGES, root("Pages", "<Page ID=\"0\" Name=\"A\"><Rel r:id=\"rId1\"/></Page>"))
        .rel(&document, "rId1", &format!("{VIS}pages"), "pages/pages.xml")
        .part(&format!("{DIR}/pages/page1.xml"), CT_PAGE, root("PageContents", ""))
        .rel(&pages, "rId1", &format!("{VIS}page"), "page1.xml")
        .part(&masters, CT_MASTERS, root("Masters", &format!("{}{}", master(1), master(2))))
        .rel(&document, "rId2", &format!("{VIS}masters"), "masters/masters.xml")
        .part(&format!("{DIR}/masters/master1.xml"), CT_MASTER, root("MasterContents", &format!("<Shapes>{square}</Shapes>")))
        .rel(&masters, "rId1", &format!("{VIS}master"), "master1.xml")
        .rel(&masters, "rId2", &format!("{VIS}master"), "master1.xml")
        .build()
}

fn set(doc: &mut Document, master: u32, name: &str, value: &str) {
    let sheet = SheetRef::Shape(ShapeRef::top(Owner::Master(master), 0));
    doc.write_cell(&sheet, &CellAddr::direct(name), CellEdit::Value(Value::from_text(value)), WriteOrigin::Drawing).unwrap();
}

/// The width and the height of the shape of each master.
fn sizes(doc: &Document) -> Vec<(String, String)> {
    let text = |sheet: &diacraft_doc::Sheet, name: &str| direct(sheet, name).value.as_ref().map(|v| v.text().to_owned()).unwrap_or_default();
    doc.masters.iter().filter_map(|m| m.shapes.get(0)).map(|s| (text(&s.sheet, "Width"), text(&s.sheet, "Height"))).collect()
}

/// A save of `edited` over `original` either refuses in words or writes a file that reads back with the sizes `edited` has.
fn refused_or_written_as_edited(edited: &Document, original: &[u8], baseline: &Document) {
    match write_with(edited, Some(&OriginalBytes { bytes: original, baseline: Some(baseline) }), &WriteOptions::default()) {
        Err(WriteError::Unsupported(_)) => {}
        Err(other) => panic!("the save refused in other words: {other}"),
        Ok(written) => assert_eq!(sizes(&read_ok(&written.bytes).0), sizes(edited), "the file does not say what the drawing says"),
    }
}

#[test]
fn an_edit_to_a_master_does_not_change_the_other_master_that_shares_its_part() {
    let original = two_masters_on_one_part();
    let (doc, _) = read_ok(&original);
    assert_eq!(sizes(&doc).len(), 2, "both masters read the part");
    let mut edited = doc.clone();
    set(&mut edited, 1, "Width", "3");
    refused_or_written_as_edited(&edited, &original, &doc);
}

#[test]
fn edits_to_two_masters_that_share_a_part_are_not_lost() {
    let original = two_masters_on_one_part();
    let (doc, _) = read_ok(&original);
    let mut edited = doc.clone();
    set(&mut edited, 1, "Width", "3");
    set(&mut edited, 2, "Height", "4");
    refused_or_written_as_edited(&edited, &original, &doc);
}
