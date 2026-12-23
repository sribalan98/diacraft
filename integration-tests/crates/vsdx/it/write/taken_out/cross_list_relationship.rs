//! A save into a file whose pages index leads one page row to a part of another list: what taking that page out does to the part.

use diacraft_opc::{Limits, Package};
use diacraft_testkit::package::{CT_DRAWING, CT_MASTER, CT_MASTERS, CT_PAGE, CT_PAGES, DIR, NS_2012, NS_R, OD, Pkg, VIS, cell, shape};
use diacraft_vsdx::{OriginalBytes, WriteOptions, write_with};

use crate::read_ok;

const CT_APP: &str = "application/vnd.openxmlformats-officedocument.extended-properties+xml";

/// A drawing of two pages and one master, whose second page's relationship leads to `target`.
fn second_page_leading_to(target: &str) -> Vec<u8> {
    let root = |name: &str, inner: &str| format!("<{name} xmlns=\"{NS_2012}\" xmlns:r=\"{NS_R}\" xml:space=\"preserve\">{inner}</{name}>");
    let page = |id: u32, name: &str, rel: u32| format!("<Page ID=\"{id}\" Name=\"{name}\"><Rel r:id=\"rId{rel}\"/></Page>");
    let shapes = format!("<Shapes>{}</Shapes>", shape(1, &cell("PinX", "1")));
    let (document, pages, masters) = (format!("{DIR}/document.xml"), format!("{DIR}/pages/pages.xml"), format!("{DIR}/masters/masters.xml"));
    Pkg::new()
        .default_type("rels", "application/vnd.openxmlformats-package.relationships+xml")
        .default_type("xml", "application/xml")
        .part(&document, CT_DRAWING, root("VisioDocument", "<StyleSheets><StyleSheet ID=\"0\" NameU=\"No Style\"/></StyleSheets>"))
        .rel("/", "rId1", &format!("{VIS}document"), &document)
        .part("/docProps/app.xml", CT_APP, "<Properties xmlns=\"http://schemas.openxmlformats.org/officeDocument/2006/extended-properties\"/>")
        .rel("/", "rId2", &format!("{OD}extended-properties"), "docProps/app.xml")
        .part(&pages, CT_PAGES, root("Pages", &format!("{}{}", page(0, "A", 1), page(1, "B", 2))))
        .rel(&document, "rId1", &format!("{VIS}pages"), "pages/pages.xml")
        .part(&format!("{DIR}/pages/page1.xml"), CT_PAGE, root("PageContents", &shapes))
        .rel(&pages, "rId1", &format!("{VIS}page"), "page1.xml")
        .rel(&pages, "rId2", &format!("{VIS}page"), target)
        .part(&masters, CT_MASTERS, root("Masters", "<Master ID=\"1\" Name=\"M\"><Rel r:id=\"rId1\"/></Master>"))
        .rel(&document, "rId2", &format!("{VIS}masters"), "masters/masters.xml")
        .part(&format!("{DIR}/masters/master1.xml"), CT_MASTER, root("MasterContents", &shapes))
        .rel(&masters, "rId1", &format!("{VIS}master"), "master1.xml")
        .build()
}

/// Takes the second page out of the drawing whose second page row leads to `target`, and saves: the file still holds `part` and `source`'s relationship to it.
fn the_part_stays(target: &str, source: &str, part: &str) {
    let original = second_page_leading_to(target);
    let (doc, _) = read_ok(&original);
    assert_eq!(doc.pages.len(), 2, "both page rows read");
    let mut edited = doc.clone();
    edited.pages.remove(1).unwrap();
    let written = write_with(&edited, Some(&OriginalBytes { bytes: &original, baseline: Some(&doc) }), &WriteOptions::default()).unwrap();
    assert_eq!(read_ok(&written.bytes).0.pages.len(), 1);
    let package = Package::read(&written.bytes, &Limits::default()).unwrap();
    assert!(package.part(part).is_some(), "{part} is gone: {:?}", written.removed);
    let rels = package.rels(source).unwrap();
    assert!(rels.items.iter().any(|r| r.target.as_deref() == Some(part)), "{source} has lost its relationship to {part}: {rels:?}");
}

#[test]
fn a_page_taken_out_whose_row_leads_to_a_master_s_part_leaves_the_part_to_the_master() {
    the_part_stays("../masters/master1.xml", "/visio/masters/masters.xml", "/visio/masters/master1.xml");
}

#[test]
fn a_page_taken_out_whose_row_leads_to_the_masters_index_leaves_the_index() {
    the_part_stays("../masters/masters.xml", "/visio/document.xml", "/visio/masters/masters.xml");
}

#[test]
fn a_page_taken_out_whose_row_leads_to_the_program_s_properties_leaves_them() {
    the_part_stays("../../docProps/app.xml", "/", "/docProps/app.xml");
}
