//! A save that gives an edited master a part of its own, in a file whose masters index named one part for two masters: what the pages that use
//! them name, and what a save refuses.

use std::collections::BTreeSet;
use std::sync::Arc;

use diacraft_doc::{CellAddr, CellEdit, Document, Owner, ShapeRef, SheetRef, Value, WriteOrigin};
use diacraft_opc::{Limits, Package};
use diacraft_testkit::package::{CT_DRAWING, CT_MASTER, CT_MASTERS, CT_PAGE, CT_PAGES, DIR, NS_2012, NS_R, OD, Pkg, VIS, cell, shape};
use diacraft_vsdx::{OriginalBytes, WriteError, WriteOptions, Written, write_with};

use crate::read_ok;

const PICTURE: &str = r#"<Shape ID="5" Type="Foreign"><Cell N="Width" V="1"/><ForeignData ForeignType="Bitmap" CompressionType="PNG"><Rel r:id="rId1"/></ForeignData></Shape>"#;

/// A drawing of one page, which holds `instances`, and two masters whose rows name the relationships `rels` and lead to one part holding `master_shape`.
fn drawing(instances: &str, master_shape: &str, rels: [&str; 2]) -> Vec<u8> {
    let root = |name: &str, inner: &str| format!("<{name} xmlns=\"{NS_2012}\" xmlns:r=\"{NS_R}\" xml:space=\"preserve\">{inner}</{name}>");
    let master = |id: u32, rel: &str| format!("<Master ID=\"{id}\" Name=\"M{id}\" NameU=\"M{id}\"><Rel r:id=\"{rel}\"/></Master>");
    let (document, pages, masters) = (format!("{DIR}/document.xml"), format!("{DIR}/pages/pages.xml"), format!("{DIR}/masters/masters.xml"));
    let (page, part) = (format!("{DIR}/pages/page1.xml"), format!("{DIR}/masters/master1.xml"));
    let mut pkg = Pkg::new()
        .default_type("rels", "application/vnd.openxmlformats-package.relationships+xml")
        .default_type("xml", "application/xml")
        .part(&document, CT_DRAWING, root("VisioDocument", "<StyleSheets><StyleSheet ID=\"0\" NameU=\"No Style\"/></StyleSheets>"))
        .rel("/", "rId1", &format!("{VIS}document"), &document)
        .part(&pages, CT_PAGES, root("Pages", "<Page ID=\"0\" Name=\"A\"><Rel r:id=\"rId1\"/></Page>"))
        .rel(&document, "rId1", &format!("{VIS}pages"), "pages/pages.xml")
        .part(&page, CT_PAGE, root("PageContents", &format!("<Shapes>{instances}</Shapes>")))
        .rel(&pages, "rId1", &format!("{VIS}page"), "page1.xml")
        .part(&masters, CT_MASTERS, root("Masters", &format!("{}{}", master(1, rels[0]), master(2, rels[1]))))
        .rel(&document, "rId2", &format!("{VIS}masters"), "masters/masters.xml")
        .part(&part, CT_MASTER, root("MasterContents", &format!("<Shapes>{master_shape}</Shapes>")))
        .rel(&masters, rels[0], &format!("{VIS}master"), "master1.xml")
        .rel(&page, "rId1", &format!("{VIS}master"), "../masters/master1.xml");
    if rels[0] != rels[1] {
        pkg = pkg.rel(&masters, rels[1], &format!("{VIS}master"), "master1.xml");
    }
    if master_shape.contains("ForeignData") {
        pkg = pkg.part(&format!("{DIR}/media/image1.png"), "image/png", b"\x89PNG a master picture").rel(
            &part,
            "rId1",
            &format!("{OD}image"),
            "../media/image1.png",
        );
    }
    pkg.build()
}

fn square() -> String {
    shape(5, &format!("{}{}", cell("Width", "1"), cell("Height", "1")))
}

fn instance(id: u32, master: u32) -> String {
    format!("<Shape ID=\"{id}\" Type=\"Shape\" Master=\"{master}\"/>")
}

fn widen(doc: &mut Document, master: u32) {
    let sheet = SheetRef::Shape(ShapeRef::top(Owner::Master(master), 0));
    doc.write_cell(&sheet, &CellAddr::direct("Width"), CellEdit::Value(Value::from_text("3")), WriteOrigin::Drawing).unwrap();
}

fn save(edited: &Document, original: &[u8], baseline: &Document) -> Result<Written, WriteError> {
    write_with(edited, Some(&OriginalBytes { bytes: original, baseline: Some(baseline) }), &WriteOptions::default())
}

/// The parts the master relationships of the page lead to.
fn parts_the_page_names(bytes: &[u8]) -> BTreeSet<String> {
    let package = Package::read(bytes, &Limits::default()).unwrap();
    let rels = package.rels("/visio/pages/page1.xml").unwrap();
    rels.of_type(&format!("{VIS}master")).filter_map(|r| r.target.clone()).collect()
}

/// The part the masters index leads to for the relationship `id`.
fn master_part(bytes: &[u8], id: &str) -> String {
    let package = Package::read(bytes, &Limits::default()).unwrap();
    package.rels("/visio/masters/masters.xml").unwrap().get(id).and_then(|r| r.target.clone()).unwrap()
}

#[test]
fn a_page_that_uses_an_edited_master_names_the_part_the_master_got() {
    let original = drawing(&instance(1, 1), &square(), ["rId1", "rId2"]);
    let (doc, _) = read_ok(&original);
    let mut edited = doc.clone();
    widen(&mut edited, 1);
    let written = save(&edited, &original, &doc).unwrap();
    let own = master_part(&written.bytes, "rId1");
    assert_ne!(own, master_part(&written.bytes, "rId2"), "the edited master has a part of its own");
    assert_eq!(parts_the_page_names(&written.bytes), BTreeSet::from([own]));
}

#[test]
fn a_page_that_uses_both_masters_names_both_parts_after_one_is_edited() {
    let original = drawing(&format!("{}{}", instance(1, 1), instance(2, 2)), &square(), ["rId1", "rId2"]);
    let (doc, _) = read_ok(&original);
    let mut edited = doc.clone();
    widen(&mut edited, 1);
    let written = save(&edited, &original, &doc).unwrap();
    let both = BTreeSet::from([master_part(&written.bytes, "rId1"), master_part(&written.bytes, "rId2")]);
    assert_eq!(both.len(), 2);
    assert_eq!(parts_the_page_names(&written.bytes), both);
}

#[test]
fn a_page_that_drops_the_instance_of_one_of_two_masters_on_a_part_keeps_the_part_for_the_other() {
    let original = drawing(&format!("{}{}", instance(1, 1), instance(2, 2)), &square(), ["rId1", "rId2"]);
    let (doc, _) = read_ok(&original);
    let mut edited = doc.clone();
    Arc::make_mut(edited.pages.get_mut(0).unwrap()).shapes.remove(0).unwrap();
    let written = save(&edited, &original, &doc).unwrap();
    assert_eq!(parts_the_page_names(&written.bytes), BTreeSet::from(["/visio/masters/master1.xml".to_owned()]));
}

#[test]
fn an_edit_to_a_master_whose_relationship_another_master_shares_is_refused_in_words() {
    let original = drawing(&instance(1, 1), &square(), ["rId1", "rId1"]);
    let (doc, _) = read_ok(&original);
    let mut edited = doc.clone();
    widen(&mut edited, 1);
    let refused = save(&edited, &original, &doc).map(|written| written.warnings);
    assert!(matches!(refused, Err(WriteError::Unsupported(_))), "{refused:?}");
}

#[test]
fn an_edited_master_that_shares_its_part_keeps_its_picture_in_the_part_it_gets() {
    let original = drawing(&instance(1, 1), PICTURE, ["rId1", "rId2"]);
    let (doc, _) = read_ok(&original);
    let mut edited = doc.clone();
    widen(&mut edited, 1);
    let written = save(&edited, &original, &doc).unwrap();
    let (back, _) = read_ok(&written.bytes);
    for master in back.masters.iter() {
        let picture = master.shapes.get(0).and_then(|s| s.foreign.as_ref()).and_then(|f| f.picture.as_ref());
        assert!(picture.is_some(), "master {} has lost its picture: {:?}", master.id, written.warnings);
    }
}
