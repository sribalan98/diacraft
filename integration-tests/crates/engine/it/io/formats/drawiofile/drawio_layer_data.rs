//! Saving a drawing whose layers hold data of their own: the page's Shape Data rows that are tagged with a
//! layer's name go back to that layer's wrapper.

use diacraft_doc::{Document, Row, SectionKey, TextPart};
use diacraft_engine::Session;
use serde_json::json;

use crate::io::formats::drawiofile::drawio_save_shapes::{attr, cell};
use crate::run;
use crate::support::native_common::Dir;

const SHAPE: &str = r#"<mxGeometry x="40" y="40" width="120" height="60" as="geometry"/></mxCell></UserObject>"#;

fn file_of(root: &str, cells: &str) -> String {
    let root = if root.is_empty() { r#"<mxCell id="0"/>"# } else { root };
    format!(
        r#"<mxfile><diagram id="p" name="P"><mxGraphModel pageWidth="850" pageHeight="1100"><root>{root}{cells}</root></mxGraphModel></diagram></mxfile>"#
    )
}

fn layer(id: &str, attrs: &str) -> String {
    format!(r#"<UserObject {attrs} id="{id}"><mxCell parent="0"/></UserObject>"#)
}

fn box_on(layer: &str, attrs: &str) -> String {
    format!(r#"<UserObject {attrs} id="S1"><mxCell vertex="1" parent="{layer}">{SHAPE}"#)
}

/// The page.
fn v73() -> String {
    v73_under("")
}

/// The page under the root cell `root`, the plain one when empty.
fn v73_under(root: &str) -> String {
    let cells = [
        r#"<mxCell id="1" parent="0"/>"#.to_owned(),
        layer("L2", r#"label="Notes" Owner="Ann" tags="draft" link="https://example.com""#),
        box_on("L2", r#"label="By %Owner%" placeholders="1""#),
    ]
    .concat();
    file_of(root, &cells)
}

fn open(dir: &Dir, input: &str) -> Session {
    let path = dir.write("in.drawio", input.as_bytes());
    let mut session = Session::isolated();
    let opened = run(&mut session, "file.open", json!({ "path": path }));
    assert_eq!(opened["file"]["variant"], "drawio", "{opened}");
    session
}

fn save_as(dir: &Dir, session: &mut Session) -> String {
    let path = dir.path("out.drawio");
    run(session, "file.save_as", json!({ "path": path }));
    std::fs::read_to_string(&path).expect("the saved file")
}

fn value(row: &Row, name: &str) -> String {
    row.cells.get(name).and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned()).unwrap_or_default()
}

fn document(session: &Session) -> &Document {
    session.document().expect("a drawing")
}

/// The page's Shape Data as `(row, label, value)`.
fn page_rows(session: &Session) -> Vec<(String, String, String)> {
    let page = document(session).first_foreground_page().expect("a page");
    page.sheet
        .section(&SectionKey::new("Property", None))
        .map(|section| {
            section
                .rows
                .iter()
                .filter_map(|row| row.name.as_deref().map(|name| (name.to_owned(), value(row, "Label"), value(row, "Value"))))
                .collect()
        })
        .unwrap_or_default()
}

fn layer_names(session: &Session) -> Vec<String> {
    let page = document(session).first_foreground_page().expect("a page");
    page.sheet.section(&SectionKey::new("Layer", None)).map(|s| s.rows.iter().map(|r| value(r, "Name")).collect()).unwrap_or_default()
}

fn shape_text(session: &Session) -> String {
    let page = document(session).first_foreground_page().expect("a page");
    let shape = page.shapes.iter().next().expect("a shape");
    shape
        .text
        .iter()
        .flat_map(|text| &text.parts)
        .map(|part| match part {
            TextPart::Chars(s) => s.to_string(),
            TextPart::Fld { text, .. } => text.to_string(),
            _ => String::new(),
        })
        .collect()
}

/// The cells of the `<root>`, up to the first shape's.
fn layer_cells(xml: &str) -> &str {
    let root = &xml[xml.find("<root>").expect("a root") + "<root>".len()..];
    &root[..root.find("id=\"s").and_then(|at| root[..at].rfind('<')).unwrap_or(root.len())]
}

fn labelled(rows: &[(String, String, String)]) -> Vec<(&str, &str)> {
    rows.iter().map(|(_, label, value)| (label.as_str(), value.as_str())).collect()
}

#[test]
fn v73_a_layers_data_and_tags_survive_an_open_and_a_save() {
    let dir = Dir::new();
    let mut session = open(&dir, &v73());
    let rows = page_rows(&session);
    assert_eq!(
        labelled(&rows),
        [("Notes: Owner", "Ann"), ("Notes: link", "https://example.com"), ("Notes: tags", "draft")],
        "the layer's data are page rows tagged with the layer's name"
    );
    let xml = save_as(&dir, &mut session);
    let wrapper = cell(&xml, "L2");
    assert!(wrapper.starts_with("<UserObject"), "{wrapper}");
    assert_eq!(attr(wrapper, "label").as_deref(), Some("Notes"), "{wrapper}");
    assert_eq!(attr(wrapper, "Owner").as_deref(), Some("Ann"), "{wrapper}");
    assert_eq!(attr(wrapper, "tags").as_deref(), Some("draft"), "{wrapper}");
    assert_eq!(attr(wrapper, "link").as_deref(), Some("https://example.com"), "{wrapper}");
    assert!(wrapper.contains(r#"<mxCell parent="0"/>"#), "{wrapper}");
    assert!(!xml.contains("drawio_layer") && !xml.contains("Notes__"), "no row is written as page data: {xml}");
    let again = open(&dir, &xml);
    assert_eq!(page_rows(&again), rows, "the reopened page holds the same rows");
    assert_eq!(layer_names(&again), ["Layer 1", "Notes"]);
    assert_eq!(shape_text(&again), "By Ann", "the placeholder stays as draw.io showed it");
}

#[test]
fn two_layers_with_one_property_name_and_the_page_keep_their_own_values() {
    let dir = Dir::new();
    let cells = [layer("1", r#"label="Base" Owner="Bo""#), layer("L2", r#"label="Notes" Owner="Ann""#)].concat();
    let mut session = open(&dir, &file_of(r#"<UserObject label="" Owner="Root" id="0"><mxCell/></UserObject>"#, &cells));
    let xml = save_as(&dir, &mut session);
    let root = cell(&xml, "0");
    assert_eq!(attr(root, "Owner").as_deref(), Some("Root"), "{root}");
    assert!(!root.contains("Owner_2") && !root.contains("Bo"), "{root}");
    assert_eq!(attr(cell(&xml, "1"), "Owner").as_deref(), Some("Bo"), "{xml}");
    assert_eq!(attr(cell(&xml, "L2"), "Owner").as_deref(), Some("Ann"), "{xml}");
}

#[test]
fn a_page_of_one_layer_that_holds_data_keeps_its_wrapper_and_name() {
    let dir = Dir::new();
    let mut session = open(&dir, &file_of("", &[layer("1", r#"label="Only" Owner="Ann""#), box_on("1", r#"label="A""#)].concat()));
    let xml = save_as(&dir, &mut session);
    assert!(layer_cells(&xml).ends_with(r#"<UserObject label="Only" Owner="Ann" id="1"><mxCell parent="0"/></UserObject>"#), "{xml}");
}

#[test]
fn layers_that_hold_no_data_are_saved_as_they_were() {
    let dir = Dir::new();
    let cells = [r#"<mxCell id="1" parent="0"/>"#.to_owned(), layer("L2", r#"label="Notes""#), box_on("L2", r#"label="A""#)].concat();
    let mut session = open(&dir, &file_of("", &cells));
    assert!(page_rows(&session).is_empty(), "{:?}", page_rows(&session));
    let xml = save_as(&dir, &mut session);
    assert_eq!(
        layer_cells(&xml),
        r#"<mxCell id="0"/><mxCell id="1" value="Layer 1" parent="0"/><mxCell id="L2" value="Notes" parent="0"/>"#,
        "{xml}"
    );
}

/// Rows whose layer is gone are saved as the page's own data: a rename or a deletion loses nothing.
#[test]
fn rows_of_a_layer_that_was_renamed_are_saved_as_the_pages_own_data() {
    let dir = Dir::new();
    let mut session = open(&dir, &v73());
    let page = document(&session).first_foreground_page().expect("a page").id;
    run(&mut session, "layer.set", json!({ "page": page, "layer": "Notes", "name": "Renamed" }));
    let xml = save_as(&dir, &mut session);
    let root = cell(&xml, "0");
    assert_eq!(attr(root, "Notes__Owner").as_deref(), Some("Ann"), "{xml}");
    assert_eq!(attr(root, "Notes__tags").as_deref(), Some("draft"), "{xml}");
    assert_eq!(attr(root, "tags"), None, "a layer's tags are not the page's: {xml}");
    assert!(cell(&xml, "L2").starts_with("<mxCell"), "the renamed layer holds nothing of the old one: {xml}");
}

/// A row the person makes is the page's own whatever its label says: only the rows the reader made go to a layer.
#[test]
fn a_row_of_the_persons_own_stays_on_the_page_though_its_label_names_a_layer() {
    let dir = Dir::new();
    let mut session = open(&dir, &v73_under(r#"<UserObject label="" Team="Core" id="0"><mxCell/></UserObject>"#));
    let page = document(&session).first_foreground_page().expect("a page").id;
    run(&mut session, "sheet.add_row", json!({ "page": page, "section": "Prop", "name": "mine" }));
    run(&mut session, "sheet.set_cell", json!({ "page": page, "cell": "Prop.mine.Label", "formula": "\"Notes: Extra\"" }));
    run(&mut session, "sheet.set_cell", json!({ "page": page, "cell": "Prop.mine.Value", "formula": "\"x\"" }));
    let xml = save_as(&dir, &mut session);
    assert_eq!(attr(cell(&xml, "L2"), "Extra"), None, "{xml}");
    assert_eq!(attr(cell(&xml, "0"), "Notes__Extra").as_deref(), Some("x"), "{xml}");
}
