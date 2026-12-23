//! A save into a file whose index names one relationship in two rows: what taking out one of the two pages or masters does to the other.

use diacraft_doc::Document;
use diacraft_testkit::package::{CT_DRAWING, CT_MASTER, CT_MASTERS, CT_PAGE, CT_PAGES, DIR, NS_2012, NS_R, Pkg, VIS, cell, shape};
use diacraft_vsdx::{OriginalBytes, WriteOptions, write_with};

use crate::read_ok;

/// A drawing of two pages and two masters. The two rows of each index hold the same relationship `Id`, so the two pages read one part, and so do the two masters.
fn rows_that_name_one_relationship() -> Vec<u8> {
    let root = |name: &str, inner: &str| format!("<{name} xmlns=\"{NS_2012}\" xmlns:r=\"{NS_R}\" xml:space=\"preserve\">{inner}</{name}>");
    let rows =
        |name: &str| -> String { (1..=2).map(|id| format!("<{name} ID=\"{id}\" Name=\"{name}{id}\"><Rel r:id=\"rId1\"/></{name}>")).collect() };
    let shapes = format!("<Shapes>{}</Shapes>", shape(1, &cell("PinX", "1")));
    let (document, pages, masters) = (format!("{DIR}/document.xml"), format!("{DIR}/pages/pages.xml"), format!("{DIR}/masters/masters.xml"));
    Pkg::new()
        .default_type("rels", "application/vnd.openxmlformats-package.relationships+xml")
        .default_type("xml", "application/xml")
        .part(&document, CT_DRAWING, root("VisioDocument", "<StyleSheets><StyleSheet ID=\"0\" NameU=\"No Style\"/></StyleSheets>"))
        .rel("/", "rId1", &format!("{VIS}document"), &document)
        .part(&pages, CT_PAGES, root("Pages", &rows("Page")))
        .rel(&document, "rId1", &format!("{VIS}pages"), "pages/pages.xml")
        .part(&format!("{DIR}/pages/page1.xml"), CT_PAGE, root("PageContents", &shapes))
        .rel(&pages, "rId1", &format!("{VIS}page"), "page1.xml")
        .part(&masters, CT_MASTERS, root("Masters", &rows("Master")))
        .rel(&document, "rId2", &format!("{VIS}masters"), "masters/masters.xml")
        .part(&format!("{DIR}/masters/master1.xml"), CT_MASTER, root("MasterContents", &shapes))
        .rel(&masters, "rId1", &format!("{VIS}master"), "master1.xml")
        .build()
}

/// The shapes on each page and in each master of the file a save of `edited` over `original` writes.
fn shapes_after_a_save(edited: &Document, original: &[u8], baseline: &Document) -> (Vec<usize>, Vec<usize>) {
    let written = write_with(edited, Some(&OriginalBytes { bytes: original, baseline: Some(baseline) }), &WriteOptions::default())
        .unwrap_or_else(|e| panic!("the save refused: {e}"));
    counts(&read_ok(&written.bytes).0)
}

fn counts(doc: &Document) -> (Vec<usize>, Vec<usize>) {
    (doc.pages.iter().map(|p| p.shapes.len()).collect(), doc.masters.iter().map(|m| m.shapes.len()).collect())
}

#[test]
fn a_page_taken_out_leaves_the_part_to_the_page_that_names_the_same_relationship() {
    let original = rows_that_name_one_relationship();
    let (doc, _) = read_ok(&original);
    assert_eq!(counts(&doc), (vec![1, 1], vec![1, 1]), "each row reads the part");
    let mut edited = doc.clone();
    edited.pages.remove(1).unwrap();
    assert_eq!(shapes_after_a_save(&edited, &original, &doc), (vec![1], vec![1, 1]));
}

#[test]
fn a_master_taken_out_leaves_the_part_to_the_master_that_names_the_same_relationship() {
    let original = rows_that_name_one_relationship();
    let (doc, _) = read_ok(&original);
    let mut edited = doc.clone();
    edited.masters.remove(1).unwrap();
    assert_eq!(shapes_after_a_save(&edited, &original, &doc), (vec![1, 1], vec![1]));
}
