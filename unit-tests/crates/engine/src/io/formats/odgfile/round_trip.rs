//! What a person set on a drawing comes back from the file a save writes, or the save says what does not.

use std::sync::Arc;

use diacraft_doc::{
    Cell, CellAddr, CellName, Document, Links, Page, Passthrough, Placed, RawAttrs, RawElement, RawNode, Shape, ShapeList, Sheet, Style, Value,
};
use serde_json::{Value as Json, json};

use super::super::flatten::{Flattened, flatten_model};
use crate::Session;
use crate::io::check::{self, Class, seams::with_tamper};

/// A session whose files are in memory, for as long as it is held.
struct Trip(Session);

impl Trip {
    fn new() -> Trip {
        crate::memfs::use_on_this_thread(true);
        let mut s = Session::new();
        s.pin_clock(Some(1_900_000_000));
        s.execute("file.new", &json!({ "units": "us" })).unwrap();
        Trip(s)
    }

    fn run(&mut self, command: &str, params: Json) -> Json {
        self.0.execute(command, &params).unwrap_or_else(|why| panic!("{command}: {why}"))
    }

    fn draw(&mut self, tool: &str, points: Json) {
        self.run("shape.draw", json!({ "page": 1, "tool": tool, "points": points }));
    }

    fn set(&mut self, id: u32, cell: &str, formula: &str) {
        self.run("sheet.set_cell", json!({ "id": id, "cell": cell, "formula": formula }));
    }

    /// Saves the drawing under this name and opens the file. → what the save answered.
    fn saved_and_opened(&mut self, name: &str) -> Json {
        let path = format!("/web/{name}");
        let saved = self.run("file.save_as", json!({ "path": path }));
        self.run("file.open", json!({ "path": path }));
        saved
    }

    fn value(&mut self, id: u32, cell: &str) -> Json {
        self.run("sheet.cell", json!({ "id": id, "cell": cell }))["value"].clone()
    }
}

impl Drop for Trip {
    fn drop(&mut self) {
        crate::memfs::use_on_this_thread(false);
    }
}

#[test]
fn the_text_margins_and_place_of_a_new_line_come_back_from_an_odg() {
    let mut trip = Trip::new();
    trip.draw("line", json!([[1.0, 1.0], [4.0, 1.0]]));
    trip.run("shape.set_text", json!({ "id": 1, "text": "yes" }));
    trip.set(1, "LeftMargin", "0.3 in");
    trip.set(1, "VerticalAlign", "2");
    let held = [trip.value(1, "LeftMargin"), trip.value(1, "VerticalAlign")];
    let saved = trip.saved_and_opened("line.odg");
    let back = [trip.value(1, "LeftMargin"), trip.value(1, "VerticalAlign")];
    assert_eq!(back, held, "and the save said {}", saved["warnings"]);
}

#[test]
fn the_line_end_of_a_new_shape_with_an_open_outline_comes_back_from_an_odg() {
    let mut trip = Trip::new();
    trip.draw("rectangle", json!([[1.0, 1.0], [3.0, 2.0]]));
    // Three sides of the rectangle: an open path, which draws its line ends.
    trip.run("sheet.delete_row", json!({ "id": 1, "section": "Geometry1", "row": 5 }));
    trip.set(1, "Geometry1.NoFill", "1");
    trip.set(1, "EndArrow", "4");
    let saved = trip.saved_and_opened("path.odg");
    assert_eq!(trip.value(1, "EndArrow"), json!(4.0), "and the save said {}", saved["warnings"]);
}

#[test]
fn a_drawing_with_a_guide_saved_as_an_odg_has_no_difference_to_tell() {
    let mut trip = Trip::new();
    trip.run("guide.add", json!({ "page": 1, "orientation": "vertical", "at": 2.5 }));
    let saved = trip.saved_and_opened("guide.odg");
    assert_eq!(trip.run("guide.list", json!({ "page": 1 }))["guides"].as_array().map(Vec::len), Some(1), "the guide came back");
    assert_eq!(saved["checked"]["classes"], json!([]));
}

#[test]
fn properties_set_on_a_drawing_opened_from_an_odg_are_in_the_file_of_another_type() {
    for name in ["other.diacraft", "other.vsdx"] {
        let mut trip = Trip::new();
        trip.draw("rectangle", json!([[1.0, 1.0], [3.0, 2.0]]));
        trip.saved_and_opened("plain.odg");
        trip.run("document.set_properties", json!({ "title": "Plan", "author": "Ann" }));
        let saved = trip.saved_and_opened(name);
        let back = trip.run("document.properties", json!({}));
        assert_eq!(
            (&back["title"], &back["author"]),
            (&json!("Plan"), &json!("Ann")),
            "{name}: the save said {} and {}",
            saved["warnings"],
            saved["checked"]["classes"]
        );
    }
}

#[test]
fn a_comment_of_an_odg_is_saved_in_a_vsdx_file_with_nothing_to_warn_of() {
    let mut trip = Trip::new();
    trip.draw("rectangle", json!([[1.0, 1.0], [3.0, 2.0]]));
    trip.run("comment.add", json!({ "id": 1, "text": "look here" }));
    trip.saved_and_opened("noted.odg");
    let saved = trip.saved_and_opened("noted.vsdx");
    assert_eq!(trip.run("comment.list", json!({}))["comments"][0]["text"], json!("look here"), "the comment is in the file whole");
    assert_eq!(saved["warnings"], json!([]));
}

#[test]
fn a_second_line_in_one_text_and_a_changed_field_in_another_are_saved_in_an_odg() {
    let mut trip = Trip::new();
    trip.draw("rectangle", json!([[1.0, 1.0], [3.0, 2.0]]));
    trip.draw("rectangle", json!([[4.0, 1.0], [6.0, 2.0]]));
    trip.run("text.insert_field", json!({ "id": 2, "category": "geometry", "field": "width" }));
    trip.saved_and_opened("field.odg");
    trip.run("shape.set_text", json!({ "id": 1, "text": "a\nb" }));
    trip.run("shape.resize", json!({ "id": 2, "x": 4.0, "y": 1.0, "width": 3.0, "height": 1.0 }));
    let saved = trip.0.execute("file.save", &json!({}));
    assert!(saved.is_ok(), "{}", saved.unwrap_err());
}

#[test]
fn a_hidden_text_of_a_drawing_opened_from_an_odg_can_be_changed_and_saved() {
    let graph = r#"<graphml xmlns="http://graphml.graphdrawing.org/xmlns" xmlns:y="http://www.yworks.com/xml/graphml">
        <key for="node" id="d0" yfiles.type="nodegraphics"/><graph id="G" edgedefault="directed"><node id="a"><data key="d0"><y:ShapeNode>
        <y:Geometry height="60" width="90" x="0" y="0"/><y:NodeLabel visible="false">old</y:NodeLabel><y:Shape type="rectangle"/>
        </y:ShapeNode></data></node></graph></graphml>"#;
    let mut trip = Trip::new();
    crate::memfs::write(std::path::Path::new("/web/hidden.graphml"), graph.as_bytes()).unwrap();
    trip.run("file.open", json!({ "path": "/web/hidden.graphml" }));
    trip.saved_and_opened("hidden.odg");
    trip.run("shape.set_text", json!({ "id": 1, "text": "new" }));
    let saved = trip.0.execute("file.save", &json!({}));
    assert!(saved.is_ok(), "{}", saved.unwrap_err());
}

/// The characters of the first shape of the drawing.
fn words(trip: &Trip) -> String {
    let shape = trip.0.document().unwrap().pages.get(0).unwrap().shapes.get(0).unwrap();
    let parts = shape.text.iter().flat_map(|text| &text.parts);
    parts.filter_map(|part| if let diacraft_doc::TextPart::Chars(chars) = part { Some(chars.as_ref()) } else { None }).collect()
}

/// Whether a paragraph of the drawing in the file holds these characters.
fn markup_holds(path: &str, characters: &str) -> bool {
    let path = std::path::Path::new(path);
    let (bytes, _) = crate::memfs::read(path, u64::MAX).unwrap();
    crate::memfs::put(path, bytes.clone(), crate::memfs::Keep::Held).unwrap();
    let file = diacraft_odg::package::Package::read(&bytes, &Default::default()).unwrap();
    std::str::from_utf8(file.part("content.xml").unwrap()).unwrap().contains(&format!(">{characters}</text:"))
}

#[test]
fn a_hidden_text_is_kept_out_of_the_markup_until_it_is_shown_again() {
    let graph = r#"<graphml xmlns="http://graphml.graphdrawing.org/xmlns" xmlns:y="http://www.yworks.com/xml/graphml">
        <key for="node" id="d0" yfiles.type="nodegraphics"/><graph id="G" edgedefault="directed"><node id="a"><data key="d0"><y:ShapeNode>
        <y:Geometry height="60" width="90" x="0" y="0"/><y:NodeLabel visible="false">old</y:NodeLabel><y:Shape type="rectangle"/>
        </y:ShapeNode></data></node></graph></graphml>"#;
    let mut trip = Trip::new();
    crate::memfs::write(std::path::Path::new("/web/shown.graphml"), graph.as_bytes()).unwrap();
    trip.run("file.open", json!({ "path": "/web/shown.graphml" }));
    trip.saved_and_opened("shown.odg");
    trip.run("shape.set_text", json!({ "id": 1, "text": "new" }));
    trip.run("file.save", json!({}));
    assert!(!markup_holds("/web/shown.odg", "new"), "a hidden text is written as no characters");
    trip.run("file.open", json!({ "path": "/web/shown.odg" }));
    assert_eq!(words(&trip), "new");
    trip.set(1, "HideText", "0");
    let saved = trip.run("file.save", json!({}));
    assert_eq!(saved["checked"]["classes"], json!([]));
    assert!(markup_holds("/web/shown.odg", "new"), "a text that is shown is written");
    trip.run("file.open", json!({ "path": "/web/shown.odg" }));
    assert_eq!(words(&trip), "new");
}

#[test]
fn a_background_page_given_to_a_page_of_an_odg_is_no_difference_to_tell() {
    let mut trip = Trip::new();
    trip.draw("rectangle", json!([[1.0, 1.0], [3.0, 2.0]]));
    trip.run("page.add", json!({}));
    trip.saved_and_opened("pages.odg");
    trip.run("page.type", json!({ "page": 2, "type": "background" }));
    trip.run("page.background", json!({ "page": 1, "background": 2 }));
    let saved = trip.run("file.save", json!({}));
    assert_eq!(saved["checked"]["classes"], json!([]));
}

#[test]
fn a_copy_of_an_organization_chart_position_in_an_odg_is_no_difference_to_tell() {
    let mut trip = Trip::new();
    trip.run("shape.drop", json!({ "stencil": "orgchart", "master": "orgchart.executive", "page": 1, "x": 3.0, "y": 5.0 }));
    trip.saved_and_opened("chart.odg");
    trip.run("shape.duplicate", json!({ "ids": [1], "page": 1 }));
    let saved = trip.run("file.save", json!({}));
    assert_eq!(saved["checked"]["classes"], json!([]));
}

#[test]
fn a_new_vsdx_file_saved_as_an_odg_has_no_difference_to_tell() {
    let mut trip = Trip::new();
    trip.draw("rectangle", json!([[1.0, 1.0], [3.0, 2.0]]));
    trip.saved_and_opened("plain.vsdx");
    let saved = trip.saved_and_opened("plain.odg");
    assert_eq!(saved["checked"]["classes"], json!([]));
}

/// Applies `change` to each shape of the drawing's first page, members of groups among them: a loss planted in the drawing that a save reads back.
fn damage(doc: &mut Document, change: fn(&mut Shape)) {
    fn damaged(list: &ShapeList, change: fn(&mut Shape)) -> ShapeList {
        let shapes = list.iter().map(|shape| {
            let mut own = Shape::clone(shape);
            change(&mut own);
            own.children = damaged(&own.children, change);
            Arc::new(own)
        });
        ShapeList::from_vec(shapes.collect())
    }
    let mut page = Page::clone(doc.pages.get(0).unwrap());
    page.shapes = damaged(&page.shapes, change);
    let _ = doc.pages.set(0, Arc::new(page));
}

/// The classes a save said differ.
fn told(saved: &Json) -> Vec<Json> {
    saved["checked"]["classes"].as_array().unwrap().iter().map(|class| class["class"].clone()).collect()
}

#[test]
fn a_fill_of_its_own_that_a_guide_loses_is_still_told() {
    let mut trip = Trip::new();
    let guide = trip.run("guide.add", json!({ "page": 1, "orientation": "vertical", "at": 2.5 }))["id"].as_u64().unwrap();
    trip.set(u32::try_from(guide).unwrap(), "FillForegnd", "RGB(1,2,3)");
    let saved = with_tamper(
        |doc| damage(doc, |shape| drop(Arc::make_mut(&mut shape.sheet).remove_cell(&CellAddr::direct("FillForegnd")))),
        || trip.run("file.save_as", json!({ "path": "/web/guide-fill.odg" })),
    );
    assert!(told(&saved).contains(&json!("style-content")), "{}", saved["checked"]);
}

/// A session on a drawing opened from an `.odg` that holds one guide, and the guide's `ID`.
fn guide_of_an_odg(name: &str) -> (Trip, u32) {
    let mut trip = Trip::new();
    let added = trip.run("guide.add", json!({ "page": 1, "orientation": "vertical", "at": 2.5 }));
    trip.saved_and_opened(name);
    (trip, u32::try_from(added["id"].as_u64().unwrap()).unwrap())
}

#[test]
fn a_fill_of_its_own_that_a_guide_loses_in_a_save_into_the_file_is_still_told() {
    let (mut trip, guide) = guide_of_an_odg("guide-lost.odg");
    trip.set(guide, "FillForegnd", "RGB(1,2,3)");
    let saved = with_tamper(
        |doc| damage(doc, |shape| drop(Arc::make_mut(&mut shape.sheet).remove_cell(&CellAddr::direct("FillForegnd")))),
        || trip.run("file.save", json!({})),
    );
    assert!(told(&saved).contains(&json!("style-content")), "{}", saved["checked"]);
}

#[test]
fn a_fill_of_its_own_set_on_a_guide_is_in_the_file_after_a_save_into_it() {
    let (mut trip, guide) = guide_of_an_odg("guide-kept.odg");
    trip.set(guide, "FillForegnd", "RGB(1,2,3)");
    let held = trip.value(guide, "FillForegnd");
    let saved = trip.run("file.save", json!({}));
    assert_eq!(told(&saved), Vec::<Json>::new(), "{}", saved["checked"]);
    trip.run("file.open", json!({ "path": "/web/guide-kept.odg" }));
    assert_eq!(trip.value(guide, "FillForegnd"), held);
}

#[test]
fn a_group_name_that_is_neither_the_old_one_nor_the_given_one_is_still_told() {
    let mut trip = Trip::new();
    trip.run("shape.drop", json!({ "stencil": "orgchart", "master": "orgchart.executive", "page": 1, "x": 3.0, "y": 5.0 }));
    trip.saved_and_opened("renamed.odg");
    trip.run("shape.duplicate", json!({ "ids": [1], "page": 1 }));
    let rename = |shape: &mut Shape| {
        if shape.name_u.as_deref().is_some_and(|name| name.starts_with("Group_")) {
            shape.name_u = Some(Arc::from("Another"));
            shape.name = Some(Arc::from("Another"));
        }
    };
    let saved = with_tamper(move |doc| damage(doc, rename), || trip.run("file.save", json!({})));
    assert_eq!(told(&saved), [json!("shape-attributes")]);
}

#[test]
fn a_master_page_that_a_page_still_names_is_told_when_the_file_lacks_it() {
    let mut trip = Trip::new();
    trip.draw("rectangle", json!([[1.0, 1.0], [3.0, 2.0]]));
    trip.saved_and_opened("masters.odg");
    // The page stays on the master page the file gave it.
    trip.draw("rectangle", json!([[4.0, 1.0], [6.0, 2.0]]));
    let saved =
        with_tamper(|doc| doc.ext.make_mut().odf.styles.retain(|style| &*style.family != "master:master-page"), || trip.run("file.save", json!({})));
    assert_eq!(told(&saved), [json!("style-content")]);
}

#[test]
fn an_element_of_the_document_is_told_when_it_is_lost_beside_an_empty_list_of_snap_angles() {
    let element = |name: &str| RawNode::Element(RawElement { name: Arc::from(name), attrs: RawAttrs::new(), children: Vec::new() });
    let trip = Trip::new();
    let after = trip.0.document().unwrap().clone();
    let mut before = after.clone();
    before.passthrough = Passthrough::from_nodes(["SnapAngles", "Another"].map(|name| Placed { after: 0, node: element(name) }).to_vec());
    let check::Outcome::Checked(checked) = check::compare(&before, &after, false) else { panic!("the drawings were not compared") };
    let classes: Vec<Class> = checked.classes.iter().map(|differs| differs.class).collect();
    assert_eq!(classes, [Class::KeptData]);
}

/// Gives each shape of the drawing a style sheet of its own links for the line and the text, which holds these numbers.
fn styled(trip: &mut Trip, cells: &[(&str, f64)]) {
    trip.0
        .edit("Style", |doc| {
            let mut sheet = Sheet { links: Links { line: Some(0), fill: Some(0), text: Some(0) }, ..Sheet::default() };
            for (name, value) in cells {
                sheet.cells.insert(CellName::new(name), Cell::constant(Value::from_number(*value).unwrap()));
            }
            let (raw, passthrough, ext) = Default::default();
            doc.styles.push(Arc::new(Style { id: 7, name: Some(Arc::from("Own")), name_u: None, sheet: Arc::new(sheet), raw, passthrough, ext }));
            damage(doc, |shape| {
                let links = &mut Arc::make_mut(&mut shape.sheet).links;
                (links.line, links.text) = (Some(7), Some(7));
            });
            Ok(())
        })
        .unwrap();
}

#[test]
fn a_copy_for_an_odg_takes_what_a_style_sheet_gives_a_new_line_and_a_new_open_shape() {
    let mut trip = Trip::new();
    trip.draw("line", json!([[1.0, 1.0], [4.0, 1.0]]));
    trip.draw("rectangle", json!([[1.0, 2.0], [3.0, 3.0]]));
    trip.run("sheet.delete_row", json!({ "id": 2, "section": "Geometry1", "row": 5 }));
    trip.set(2, "Geometry1.NoFill", "1");
    styled(&mut trip, &[("LeftMargin", 0.25), ("EndArrow", 4.0), ("EndArrowSize", 3.0)]);
    let copy = flatten_model(trip.0.document().unwrap(), &Flattened::default(), u64::MAX).unwrap().doc.unwrap();
    let held = |id: u32, name: &str| {
        let shape = copy.pages.get(0).unwrap().shapes.iter().find(|shape| shape.id == id).unwrap();
        shape.sheet.cells.get(name).and_then(|cell| cell.value.as_ref()).and_then(Value::number)
    };
    assert_eq!(
        [held(1, "LeftMargin"), held(1, "EndArrow"), held(2, "EndArrow"), held(2, "EndArrowSize")],
        [Some(0.25), Some(4.0), Some(4.0), Some(3.0)]
    );
}

#[test]
fn the_size_of_a_line_end_that_a_new_line_has_none_of_comes_back_from_an_odg() {
    let mut trip = Trip::new();
    trip.draw("line", json!([[1.0, 1.0], [4.0, 1.0]]));
    trip.set(1, "BeginArrowSize", "4");
    let saved = trip.saved_and_opened("size.odg");
    assert_eq!(trip.value(1, "BeginArrowSize"), json!(4.0), "and the save said {}", saved["warnings"]);
}

#[test]
fn a_property_taken_away_before_a_save_of_another_type_stays_away() {
    for name in ["gone.diacraft", "gone.vsdx"] {
        let mut trip = Trip::new();
        trip.draw("rectangle", json!([[1.0, 1.0], [3.0, 2.0]]));
        trip.run("document.set_properties", json!({ "company": "Acme", "author": "Ann" }));
        trip.saved_and_opened("full.odg");
        trip.run("document.set_properties", json!({ "company": "" }));
        let saved = trip.saved_and_opened(name);
        let back = trip.run("document.properties", json!({}));
        assert_eq!(
            (back["company"].as_str().unwrap_or_default(), &back["author"]),
            ("", &json!("Ann")),
            "{name}: the save said {} and {}",
            saved["warnings"],
            saved["checked"]["classes"]
        );
    }
}
