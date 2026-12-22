//! Saving a drawing's draw.io tags: a shape's or a page's `drawio_tags` row goes
//! back as the wrapper's `tags` attribute, and never as a property.

use diacraft_doc::{Document, Owner, Row, Sheet};
use diacraft_engine::Session;
use serde_json::json;

use crate::io::formats::drawiofile::drawio_save_shapes::{attr, cell};
use crate::run;
use crate::support::native_common::Dir;

const PAGE_TAGS: &str = r#"<UserObject label="" tags="draft review" Owner="Ann" id="0"><mxCell/></UserObject>"#;

fn file_of(root: &str) -> String {
    format!(
        r#"<mxfile><diagram id="p" name="P"><mxGraphModel pageWidth="850" pageHeight="1100"><root>{root}<mxCell id="1" parent="0"/></root></mxGraphModel></diagram></mxfile>"#
    )
}

fn vertex_wrapper(attrs: &str) -> String {
    format!(
        r#"<mxCell id="0"/><UserObject id="a" label="A" {attrs}><mxCell vertex="1" parent="1"><mxGeometry x="40" y="40" width="120" height="60" as="geometry"/></mxCell></UserObject>"#
    )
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

fn row_text(row: &Row, name: &str) -> String {
    row.cells.get(name).and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned()).unwrap_or_default()
}

fn property_rows(sheet: &Sheet) -> Vec<(String, String, String)> {
    sheet
        .section(&diacraft_doc::SectionKey::new("Property", None))
        .map(|section| {
            section
                .rows
                .iter()
                .filter_map(|row| row.name.as_deref().map(|name| (name.to_owned(), row_text(row, "Label"), row_text(row, "Value"))))
                .collect()
        })
        .unwrap_or_default()
}

fn shape_rows(doc: &Document, page: u32, id: u32) -> Vec<(String, String, String)> {
    let at = doc.find_shape(Owner::Page(page), id).expect("the shape");
    let shape = doc.shape(&at).expect("the shape");
    property_rows(&shape.sheet)
}

fn page_rows(session: &Session) -> Vec<(String, String, String)> {
    property_rows(&session.document().expect("a drawing").first_foreground_page().expect("a page").sheet)
}

fn root_cell(xml: &str) -> &str {
    let at = xml.find("<root>").expect("a root element") + "<root>".len();
    let rest = &xml[at..];
    if rest.starts_with("<mxCell id=\"0\"/>") {
        "<mxCell id=\"0\"/>"
    } else if rest.starts_with("<UserObject") {
        let end = rest.find("</UserObject>").expect("the root wrapper ends") + "</UserObject>".len();
        &rest[..end]
    } else {
        panic!("unexpected root start: {}", &rest[..rest.len().min(120)]);
    }
}

#[test]
fn a_shapes_tags_are_saved_as_the_wrappers_tags_attribute() {
    let dir = Dir::new();
    let mut session = open(&dir, &file_of(&vertex_wrapper(r#"tags="red blue""#)));
    let doc = session.document().expect("a drawing");
    let page = doc.first_foreground_page().expect("a page");
    let shape = page.shapes.iter().next().expect("a shape");
    assert_eq!(
        shape_rows(doc, page.id, shape.id),
        [("drawio_tags".to_owned(), "tags".to_owned(), "red blue".to_owned())],
        "the reader keeps the tags as one shape data row"
    );
    let id = shape.id;
    let xml = save_as(&dir, &mut session);
    let wrapper = cell(&xml, &format!("s{id}"));
    assert_eq!(attr(wrapper, "tags").as_deref(), Some("red blue"), "{wrapper}");
    assert!(!wrapper.contains("tags_"), "no property takes a tags_ name: {wrapper}");
    assert_eq!(attr(wrapper, "label").as_deref(), Some("A"), "{wrapper}");
}

#[test]
fn a_shape_with_no_tags_row_writes_no_tags_attribute() {
    let dir = Dir::new();
    let mut session = open(&dir, &file_of(&vertex_wrapper(r#"Owner="Ann""#)));
    let id = session.document().expect("a drawing").first_foreground_page().expect("a page").shapes.iter().next().expect("a shape").id;
    let xml = save_as(&dir, &mut session);
    let wrapper = cell(&xml, &format!("s{id}"));
    assert_eq!(attr(wrapper, "Owner").as_deref(), Some("Ann"), "{wrapper}");
    assert_eq!(attr(wrapper, "tags"), None, "{wrapper}");
    assert!(!wrapper.contains("tags_"), "{wrapper}");
}

#[test]
fn a_shape_whose_tags_row_is_empty_has_no_wrapper_and_no_tags() {
    let dir = Dir::new();
    let mut session = open(&dir, &file_of(&vertex_wrapper(r#"tags="red blue""#)));
    let (page, id) = {
        let doc = session.document().expect("a drawing");
        let page = doc.first_foreground_page().expect("a page");
        (page.id, page.shapes.iter().next().expect("a shape").id)
    };
    run(&mut session, "sheet.set_cell", json!({ "page": page, "id": id, "cell": "Prop.drawio_tags.Value", "formula": "\"\"" }));
    let xml = save_as(&dir, &mut session);
    let element = cell(&xml, &format!("s{id}"));
    assert!(!element.contains("UserObject"), "{element}");
    assert_eq!(attr(element, "value").as_deref(), Some("A"), "{element}");
    assert_eq!(attr(element, "tags"), None, "{element}");
    assert!(!element.contains("tags_"), "{element}");
}

#[test]
fn a_pages_tags_are_kept_as_a_page_row_and_saved_as_the_root_wrappers_tags_attribute() {
    let dir = Dir::new();
    let mut session = open(&dir, &file_of(PAGE_TAGS));
    let rows = page_rows(&session);
    assert!(rows.iter().any(|(name, label, value)| name == "drawio_tags" && label == "tags" && value == "draft review"), "{rows:?}");
    assert!(rows.iter().any(|(name, label, value)| name == "Owner" && label == "Owner" && value == "Ann"), "{rows:?}");
    assert!(rows.iter().all(|(name, ..)| name != "tags"), "the root's tags are not a property: {rows:?}");
    let xml = save_as(&dir, &mut session);
    assert_eq!(root_cell(&xml), PAGE_TAGS, "{xml}");
    assert!(!xml.contains("tags_"), "no property takes a tags_ name: {xml}");
    let again = open(&dir, &xml);
    assert_eq!(page_rows(&again), rows, "the reopened page holds the same rows");
}

#[test]
fn a_pages_empty_tags_row_writes_no_tags_attribute_and_no_wrapper_when_nothing_else_is_left() {
    let dir = Dir::new();
    let mut session = open(&dir, &file_of(PAGE_TAGS));
    let page = session.document().expect("a drawing").first_foreground_page().expect("a page").id;
    run(&mut session, "sheet.set_cell", json!({ "page": page, "cell": "Prop.drawio_tags.Value", "formula": "\"\"" }));
    let xml = save_as(&dir, &mut session);
    assert_eq!(root_cell(&xml), r#"<UserObject label="" Owner="Ann" id="0"><mxCell/></UserObject>"#, "{xml}");
    assert!(!xml.contains("tags_"), "{xml}");
    run(&mut session, "sheet.delete_row", json!({ "page": page, "section": "Prop", "row": "Owner" }));
    let xml = save_as(&dir, &mut session);
    assert_eq!(root_cell(&xml), r#"<mxCell id="0"/>"#, "{xml}");
    assert!(!xml.contains("UserObject"), "{xml}");
}
