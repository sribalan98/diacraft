//! A save that takes a page or a solution out of a file of which one relationships part does not read, and may name anything.

use std::sync::Arc;

use diacraft_opc::{Limits, Package};
use diacraft_testkit::package::{
    CT_DRAWING, CT_MASTER, CT_MASTERS, CT_PAGE, CT_PAGES, DIR, NS_2012, NS_R, PageSpec, Pkg, VIS, VsdxBuilder, cell, shape,
};
use diacraft_vsdx::{OriginalBytes, WriteOptions, write_with};

use crate::read_ok;

/// `package` with another program's part, whose relationships part is cut off.
fn with_a_part_whose_relationships_do_not_read(package: Pkg) -> Pkg {
    package.part("/visio/other.xml", "application/xml", "<other/>").part_without_override("/visio/_rels/other.xml.rels", "<Relationships")
}

#[test]
fn a_page_taken_out_does_not_take_a_master_s_part_with_it_when_a_relationships_part_does_not_read() {
    let root = |name: &str, inner: &str| format!("<{name} xmlns=\"{NS_2012}\" xmlns:r=\"{NS_R}\" xml:space=\"preserve\">{inner}</{name}>");
    let page = |id: u32, rel: u32| format!("<Page ID=\"{id}\" Name=\"P{id}\"><Rel r:id=\"rId{rel}\"/></Page>");
    let shapes = format!("<Shapes>{}</Shapes>", shape(1, &cell("PinX", "1")));
    let (document, pages, masters) = (format!("{DIR}/document.xml"), format!("{DIR}/pages/pages.xml"), format!("{DIR}/masters/masters.xml"));
    let drawing = Pkg::new()
        .default_type("rels", "application/vnd.openxmlformats-package.relationships+xml")
        .default_type("xml", "application/xml")
        .part(&document, CT_DRAWING, root("VisioDocument", "<StyleSheets><StyleSheet ID=\"0\" NameU=\"No Style\"/></StyleSheets>"))
        .rel("/", "rId1", &format!("{VIS}document"), &document)
        .part(&pages, CT_PAGES, root("Pages", &format!("{}{}", page(0, 1), page(1, 2))))
        .rel(&document, "rId1", &format!("{VIS}pages"), "pages/pages.xml")
        .part(&format!("{DIR}/pages/page1.xml"), CT_PAGE, root("PageContents", &shapes))
        .rel(&pages, "rId1", &format!("{VIS}page"), "page1.xml")
        .rel(&pages, "rId2", &format!("{VIS}page"), "../masters/master1.xml")
        .part(&masters, CT_MASTERS, root("Masters", "<Master ID=\"1\" Name=\"M\"><Rel r:id=\"rId1\"/></Master>"))
        .rel(&document, "rId2", &format!("{VIS}masters"), "masters/masters.xml")
        .part(&format!("{DIR}/masters/master1.xml"), CT_MASTER, root("MasterContents", &shapes))
        .rel(&masters, "rId1", &format!("{VIS}master"), "master1.xml");
    let original = with_a_part_whose_relationships_do_not_read(drawing).build();
    let (doc, _) = read_ok(&original);
    assert_eq!(doc.pages.len(), 2, "both page rows read");
    let mut edited = doc.clone();
    edited.pages.remove(1).unwrap();
    // A save may refuse in words. One that writes the file keeps the master's part.
    if let Ok(written) = write_with(&edited, Some(&OriginalBytes { bytes: &original, baseline: Some(&doc) }), &WriteOptions::default()) {
        let package = Package::read(&written.bytes, &Limits::default()).unwrap();
        assert!(package.part("/visio/masters/master1.xml").is_some(), "the master's part is gone: {:?}", written.removed);
    }
}

#[test]
fn shape_data_sets_taken_out_are_saved_when_a_relationships_part_does_not_read() {
    let cells: String = ["Label", "Prompt", "Type", "Format", "Value", "SortKey", "Invisible", "Ask", "LangID", "Calendar"]
        .iter()
        .map(|name| format!("<{name} result=\"\"/>"))
        .collect();
    let part = format!(
        r#"<SolutionXML Name="CustomPropertySets"><Custom_Property_Sets Version="11.0"><Set_Defns><Set name="Asset"><CustProp rowname="Owner">{cells}</CustProp></Set></Set_Defns></Custom_Property_Sets></SolutionXML>"#
    );
    let original = VsdxBuilder::new()
        .page(PageSpec::new(1, "P"))
        .solution("CustomPropertySets", &part)
        .with(with_a_part_whose_relationships_do_not_read(Pkg::new()))
        .build();
    let (doc, _) = read_ok(&original);
    assert!(!doc.shape_data_sets.sets.is_empty(), "the set is read");
    let mut edited = doc.clone();
    edited.shape_data_sets = Arc::default();
    let written = write_with(&edited, Some(&OriginalBytes { bytes: &original, baseline: Some(&doc) }), &WriteOptions::default()).unwrap();
    assert!(read_ok(&written.bytes).0.shape_data_sets.sets.is_empty(), "the set is back: {:?}", written.warnings);
}
