//! A shape of a drawing opened from an `.odg` that is renamed, moved or worked out from another is saved as the session shows it: its own element says the new name, the new curve and the new
//! outline. The drawings are written by hand from the standard (`odg_build.rs`), and every edit is a command.

use diacraft_doc::{Document, SectionKey, Shape};
use diacraft_engine::Session;
use serde_json::{Value, json};

use crate::run;
use crate::support::odg_build::{Dir, Drawing, content_of, id_of, open_bytes_in, rect};

/// A page of `shapes` opened from the file `a.odg` of `dir`.
fn opened(dir: &Dir, shapes: &str) -> Session {
    open_bytes_in(dir, "a.odg", &Drawing::new().page(shapes).bytes())
}

/// The shape called `name` of the first page, at the top level or in a group of it.
fn shape<'a>(doc: &'a Document, name: &str) -> &'a Shape {
    let page = doc.pages.get(0).unwrap();
    let members = page.shapes.iter().flat_map(|s| s.children.iter());
    page.shapes.iter().chain(members).find(|s| s.name_u.as_deref() == Some(name)).unwrap_or_else(|| panic!("no shape {name}"))
}

/// The number the cell of a row of the first `Geometry` section holds, by the row's place (0 for the section's own cells).
fn geometry(shape: &Shape, row: usize, cell: &str) -> Option<f64> {
    let section = shape.sheet.section(&SectionKey::new("Geometry", Some(0)))?;
    let cells = if row == 0 { &section.cells } else { &section.rows.get(row - 1)?.cells };
    cells.get(cell)?.value.as_ref()?.number()
}

/// The drawing read again from the file called `name`.
fn again(dir: &Dir, name: &str) -> Session {
    open_bytes_in(dir, "again.odg", &dir.read(name))
}

/// The warnings of a save.
fn warnings(said: &Value) -> Vec<String> {
    said["warnings"].as_array().map_or_else(Vec::new, |list| list.iter().map(|w| w.as_str().unwrap_or_default().to_owned()).collect())
}

/// A shape of the file renamed by the command is saved, and the file's own name attribute says the new name (`draw:name` is written again when the name is edited).
#[test]
fn a_renamed_shape_is_saved_with_its_new_name_in_the_file() {
    let dir = Dir::new();
    let mut s = opened(&dir, &rect("Box A", (1.0, 1.0, 3.0, 2.0), "A"));
    let id = id_of(s.document().unwrap(), 0, "Box A");
    run(&mut s, "shape.rename", json!({ "id": id, "name": "Box B" }));
    let said = s.execute("file.save", &json!({}));
    assert!(said.is_ok(), "the save of a renamed shape: {}", said.unwrap_err());
    let content = content_of(&dir.read("a.odg"));
    assert!(content.contains(r#"draw:name="Box B""#) && !content.contains("Box A"), "{content}");
}

/// A curved connector of the file that is moved has its curve written where it is now, as every other route is.
#[test]
fn a_moved_curved_connector_is_saved_with_its_curve_at_the_new_place() {
    let dir = Dir::new();
    let mut s = opened(
        &dir,
        r#"<draw:connector draw:style-name="gr1" draw:name="k" draw:type="curve" svg:x1="2cm" svg:y1="2cm" svg:x2="7cm" svg:y2="6cm" svg:d="M2000 2000c2500 0 2500 4000 5000 4000" svg:viewBox="0 0 5001 4001"/>"#,
    );
    let id = id_of(s.document().unwrap(), 0, "k");
    run(&mut s, "shape.move", json!({ "ids": [id], "dx": 1.0, "dy": 0.0 }));
    let said = run(&mut s, "file.save", json!({}));
    let content = content_of(&dir.read("a.odg"));
    assert!(content.contains(r#"svg:x1="4.54cm""#), "the end moved an inch: {content}");
    assert_eq!(warnings(&said), Vec::<String>::new(), "{content}");
    assert!(!content.contains("M2000 2000"), "the curve is where it was: {content}");
}

/// A shape whose outline is worked out from another shape is written as it is drawn once the other shape changes: its own element is not left as it was.
#[test]
fn an_outline_worked_out_from_another_shape_is_saved_as_it_is_drawn_after_that_shape_changes() {
    let dir = Dir::new();
    let mut s = opened(&dir, &[rect("A", (1.0, 1.0, 4.0, 2.0), "a"), rect("B", (8.0, 1.0, 4.0, 2.0), "b")].concat());
    let (a, b) = (id_of(s.document().unwrap(), 0, "A"), id_of(s.document().unwrap(), 0, "B"));
    run(&mut s, "sheet.set_cell", json!({ "id": b, "cell": "Geometry1.X2", "formula": format!("Sheet.{a}!Width*0.5") }));
    run(&mut s, "file.save", json!({}));
    run(&mut s, "sheet.set_cell", json!({ "id": a, "cell": "Width", "formula": "6 cm" }));
    let drawn = |doc: &Document| geometry(shape(doc, "B"), 2, "X").unwrap();
    let session = drawn(s.document().unwrap());
    assert!((session - 3.0 / 2.54).abs() < 1.0e-6, "the outline follows the other shape in the session: {session}");
    run(&mut s, "file.save", json!({}));
    let read = drawn(again(&dir, "a.odg").document().unwrap());
    assert!((read - session).abs() < 1.0e-3, "the outline read again is {read} in wide, and {session} in the session");
}

/// A custom shape whose outline is worked out from its own equations is stretched by its frame: a resize writes the frame and leaves the equations in the file.
#[test]
fn a_resized_custom_shape_keeps_the_equations_of_its_outline() {
    let dir = Dir::new();
    let mut s = opened(
        &dir,
        r#"<draw:custom-shape draw:style-name="gr1" draw:name="R" svg:x="1cm" svg:y="1cm" svg:width="4cm" svg:height="2cm"><draw:enhanced-geometry svg:viewBox="0 0 21600 21600" draw:type="non-primitive" draw:modifiers="5400" draw:enhanced-path="M 0 0 L ?f0 0 21600 21600 0 21600 Z N"><draw:equation draw:name="f0" draw:formula="$0 *2"/></draw:enhanced-geometry></draw:custom-shape>"#,
    );
    let id = id_of(s.document().unwrap(), 0, "R");
    run(&mut s, "sheet.set_cell", json!({ "id": id, "cell": "Width", "formula": "8 cm" }));
    run(&mut s, "file.save", json!({}));
    let content = content_of(&dir.read("a.odg"));
    assert!(content.contains(r#"svg:width="8cm""#), "the frame is as wide as the shape: {content}");
    assert!(content.contains("?f0 0") && content.contains("draw:equation"), "the outline keeps its equations: {content}");
}

/// A save with no edit writes nothing, though the outline of one shape is worked out from another.
#[test]
fn a_drawing_with_an_outline_worked_out_from_another_shape_saves_again_as_the_same_bytes() {
    let dir = Dir::new();
    let mut s = opened(&dir, &[rect("A", (1.0, 1.0, 4.0, 2.0), "a"), rect("B", (8.0, 1.0, 4.0, 2.0), "b")].concat());
    let (a, b) = (id_of(s.document().unwrap(), 0, "A"), id_of(s.document().unwrap(), 0, "B"));
    run(&mut s, "sheet.set_cell", json!({ "id": b, "cell": "Geometry1.X2", "formula": format!("Sheet.{a}!Width*0.5") }));
    run(&mut s, "file.save", json!({}));
    let saved = dir.read("a.odg");
    run(&mut s, "file.save", json!({}));
    assert_eq!(dir.read("a.odg"), saved, "the session saves again");
    let mut opened_again = again(&dir, "a.odg");
    run(&mut opened_again, "file.save", json!({}));
    assert_eq!(dir.read("again.odg"), saved, "the file opened again saves as it was");
}

/// A data graphic given to a shape of the file makes the shape a group, which a save into the file does not write: the refusal says that, not that a style changed.
#[test]
fn a_data_graphic_given_to_a_shape_of_the_file_is_refused_in_words_that_name_it() {
    let dir = Dir::new();
    let mut s = opened(&dir, &rect("Box A", (1.0, 1.0, 3.0, 2.0), "A"));
    let id = id_of(s.document().unwrap(), 0, "Box A");
    // A data graphic made of items draws them as members of the shape, which becomes a group; a design's graphic stands beside the shape and saves.
    run(&mut s, "shapedata.define", json!({ "id": id, "fields": [{ "label": "Cost", "type": "number", "value": "3" }] }));
    run(&mut s, "data_graphic.define", json!({ "name": "Price", "items": [{ "type": "text", "field": "{Cost}" }] }));
    run(&mut s, "data_graphic.apply", json!({ "graphic": "Price", "ids": [id] }));
    let words = s.execute("file.save", &json!({})).unwrap_err().to_string();
    assert!(words.contains("into a group"), "{words}");
}
