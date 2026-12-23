//! The page layouts of a drawing written from the model alone: a property of a layout that no cell reads stays with the layout of its master page, so another
//! program finds it where the drawing had it.
//!
//! Every drawing is a flat one, read by the real reader, written by `write_with(doc, None, ..)` and read back.

use diacraft_doc::Document;
use diacraft_odg::{Limits, WriteOptions, read, write_with};

use crate::write::splice::write_backgrounds::set_page_size;

/// The property that no page cell reads.
const PROPERTY: &str = "style:footnote-max-height";

/// A line that a master page holds, which makes it a background page.
const LINE: &str = r#"<draw:line draw:layer="backgroundobjects" svg:x1="1cm" svg:y1="1cm" svg:x2="5cm" svg:y2="1cm"/>"#;

/// A page layout `name`, `height` high, holding `PROPERTY` as `value` and the foreign property `ex:hint`.
fn layout(name: &str, height: &str, value: &str) -> String {
    format!(
        r#"<style:page-layout style:name="{name}"><style:page-layout-properties {PROPERTY}="{value}" ex:hint="of-{name}" fo:margin-top="1cm" fo:margin-bottom="1cm" fo:margin-left="1cm" fo:margin-right="1cm" fo:page-width="21cm" fo:page-height="{height}" style:print-orientation="portrait"/></style:page-layout>"#
    )
}

/// A flat drawing of `layouts`, `masters` and `pages`.
fn flat(layouts: &[String], masters: &str, pages: &str) -> Vec<u8> {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?><office:document xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" xmlns:style="urn:oasis:names:tc:opendocument:xmlns:style:1.0" xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" xmlns:text="urn:oasis:names:tc:opendocument:xmlns:text:1.0" xmlns:fo="urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0" xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0" xmlns:ex="urn:example:extension" office:mimetype="application/vnd.oasis.opendocument.graphics" office:version="1.3"><office:styles/><office:automatic-styles>{}</office:automatic-styles><office:master-styles>{masters}</office:master-styles><office:body><office:drawing>{pages}</office:drawing></office:body></office:document>"#,
        layouts.concat()
    )
    .into_bytes()
}

fn master(name: &str, layout: &str, holds: &str) -> String {
    format!(r#"<style:master-page style:name="{name}" style:page-layout-name="{layout}">{holds}</style:master-page>"#)
}

fn page(name: &str, master: &str) -> String {
    format!(r#"<draw:page draw:name="{name}" draw:master-page-name="{master}"/>"#)
}

fn open(bytes: &[u8]) -> Document {
    read(bytes, &Limits::default()).unwrap_or_else(|e| panic!("the drawing does not read: {e}")).0
}

/// `doc` written as a new drawing from the model alone, and read back.
fn saved(doc: &Document) -> Document {
    let written = write_with(doc, None, &WriteOptions::default()).unwrap_or_else(|e| panic!("the writer refused: {e}"));
    open(&written.bytes)
}

/// The value of the layout's property `name` of the page called `page` of `doc`.
fn property<'a>(doc: &'a Document, page: &str, name: &str) -> Option<&'a str> {
    let page = doc
        .pages
        .iter()
        .find(|p| &*p.name == page)
        .unwrap_or_else(|| panic!("no page {page}: {:?}", doc.pages.iter().map(|p| &p.name).collect::<Vec<_>>()));
    page.ext.get()?.odf.layout_props.get(name)
}

#[test]
fn a_layout_property_that_no_cell_reads_is_written_with_the_layout() {
    let drawing = flat(&[layout("PM0", "29.7cm", "0cm")], &master("Default", "PM0", LINE), &page("p1", "Default"));
    let back = saved(&open(&drawing));
    assert_eq!(property(&back, "p1", PROPERTY), Some("0cm"));
    assert_eq!(property(&back, "Default", PROPERTY), Some("0cm"));
}

#[test]
fn a_background_page_that_no_page_is_on_keeps_the_properties_of_its_layout() {
    for height in ["29.7cm", "21cm"] {
        let layouts = [layout("PM0", "29.7cm", "0cm"), layout("PM1", height, "2cm")];
        let masters = format!("{}{}", master("Default", "PM0", ""), master("Spare", "PM1", LINE));
        let back = saved(&open(&flat(&layouts, &masters, &page("p1", "Default"))));
        assert_eq!(property(&back, "Spare", PROPERTY), Some("2cm"), "{height}");
        assert_eq!(property(&back, "Spare", "ex:hint"), Some("of-PM1"), "{height}");
        assert_eq!(property(&back, "p1", PROPERTY), Some("0cm"), "{height}");
    }
}

#[test]
fn two_background_pages_of_one_size_keep_the_properties_of_their_own_layouts() {
    let layouts = [layout("PM0", "29.7cm", "0cm"), layout("PM1", "29.7cm", "2cm")];
    let masters = format!("{}{}", master("A", "PM0", LINE), master("B", "PM1", LINE));
    let pages = format!("{}{}", page("p1", "A"), page("p2", "B"));
    let back = saved(&open(&flat(&layouts, &masters, &pages)));
    for (name, value) in [("A", "0cm"), ("p1", "0cm"), ("B", "2cm"), ("p2", "2cm")] {
        assert_eq!(property(&back, name, PROPERTY), Some(value), "{name}");
    }
}

#[test]
fn a_background_page_that_was_resized_keeps_the_properties_of_its_layout() {
    let layouts = [layout("PM0", "29.7cm", "0cm"), layout("PM1", "29.7cm", "2cm")];
    let masters = format!("{}{}", master("Default", "PM0", ""), master("Spare", "PM1", LINE));
    let mut doc = open(&flat(&layouts, &masters, &page("p1", "Default")));
    let at = (0..doc.pages.len()).find(|&i| doc.pages.get(i).is_some_and(|p| p.background)).expect("a background page");
    set_page_size(&mut doc, at, (11.0, 8.5));
    let back = saved(&doc);
    assert_eq!(property(&back, "Spare", PROPERTY), Some("2cm"));
    assert_eq!(property(&back, "Spare", "ex:hint"), Some("of-PM1"));
}
