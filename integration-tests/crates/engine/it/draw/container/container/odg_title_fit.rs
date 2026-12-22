//! The two release drawings, saved with the same public commands, and read with and without the private cells.
//!
//! The three vectors pin the held text geometry by save route: the
//! model writer keeps the held `draw:text-areas` and writes the session's `TxtAngle`, while the splice writer leaves the
//! held `draw:enhanced-geometry` byte for byte, one rectangle or two.

use super::{add_container, info, near};
use crate::draw::connect::conn_points::conn_points_files::without_extension_attributes;
use crate::draw::shapes::edit::{doc, drop_shape, num};
use crate::io::check::save_check_misses::{all, parse};
use crate::io::formats::odgfile::odg_flip_model::{Saved, open_by, save_and_reopen, the_shape};
use crate::run;
use crate::support::native_common::opened;
use crate::support::odg_build::{Dir, content_of, read_back};
use diacraft_doc::{CellAddr, Document, Owner, Resolver, RowKey, Shape, SheetRef, TextPart};
use diacraft_engine::Session;
use serde_json::json;

fn says(shape: &Shape, words: &str) -> bool {
    shape.text.as_ref().is_some_and(|text| text.parts.iter().any(|p| matches!(p, TextPart::Chars(c) if c.as_ref() == words)))
}

/// Read only the text style actually named by the visible span. The reader probe distinguished this from a size
/// on the surrounding graphic style, even though both bindings produce the same size in the DiaCraft reader.
fn span_size(bytes: &[u8], words: &str) -> f64 {
    let root = parse(&content_of(bytes));
    let mut elements = Vec::new();
    all(&root, &mut elements);
    let span = elements.iter().find(|e| e.name == "text:span" && e.text() == words).unwrap();
    let name = span.attr("text:style-name").unwrap();
    let style = elements.iter().find(|e| e.attr("style:name") == Some(name) && e.attr("style:family") == Some("text")).unwrap();
    let size = style.child("text-properties").and_then(|p| p.attr("fo:font-size")).expect("the span's own font size");
    size.strip_suffix("pt").unwrap().parse().unwrap()
}

fn standard_titles(bytes: &[u8], source: &Document, side: &str, intake: &str) {
    let (standard, _) = read_back(&without_extension_attributes(bytes));
    let shapes = &standard.page(1).unwrap().shapes;
    for (words, original) in [(intake, 9), ("Approved", 15)] {
        let title = shapes.iter().flat_map(|s| s.children.iter()).find(|c| says(c, words)).expect("editable title inside a group");
        let at = SheetRef::Shape(source.find_shape(Owner::Page(1), original).unwrap());
        let size = CellAddr::in_row("Character", None, RowKey::Ix(0), "Size");
        let want = Resolver::new(source).resolve(&at, &size).unwrap().value.cell.unwrap().value.as_ref().unwrap().number().unwrap();
        assert!(near(span_size(bytes, words), want * 72.0), "{side} {words}: the model's size is {} pt", want * 72.0);
        for cell in ["Width", "Height", "TxtPinX", "TxtPinY", "TxtWidth", "TxtHeight", "TxtAngle", "LeftMargin", "RightMargin"] {
            let want = num(source, original, cell);
            let got = num(&standard, title.id, cell);
            assert!(near(got, want), "{side} {words}: {cell} is {got}, expected {want}");
        }
    }
    for (words, original) in [("Gate", 1), ("Review", 2)] {
        let member = shapes.iter().find(|s| says(s, words)).unwrap();
        for cell in ["PinX", "PinY", "Width", "Height"] {
            assert!(near(num(&standard, member.id, cell), num(source, original, cell)), "{side} {words}: {cell}");
        }
    }
}

#[test]
fn both_container_title_strips_give_the_rotated_word_its_model_line_length() {
    for side in ["left", "right"] {
        let mut s = Session::isolated();
        run(&mut s, "file.new", json!({}));
        let gate = drop_shape(&mut s, "rectangle", 2.0, 6.0);
        let review = drop_shape(&mut s, "rectangle", 6.0, 3.0);
        run(&mut s, "shape.set_text", json!({"id":gate,"text":"Gate"}));
        run(&mut s, "shape.set_text", json!({"id":review,"text":"Review"}));
        let harbor = add_container(&mut s, json!({"ids":[gate],"style":"harbor-hinge","heading":"Intake"}));
        let reed = add_container(&mut s, json!({"ids":[review],"style":"reed-sleeve","heading":"Approved"}));
        if side == "right" {
            for id in [harbor, reed] {
                run(&mut s, "container.heading", json!({"ids":[id],"side":side}));
            }
        }
        let size_cell = json!({"page":1,"id":9,"cell":"Char.Size"});
        let inherited = run(&mut s, "sheet.cell", size_cell.clone());
        let before = info(&mut s, &[harbor, reed]);
        let source = doc(&s).clone();
        let dir = Dir::new();
        let path = dir.path("titles.odg");
        run(&mut s, "file.save_as", json!({"path":path}));
        let bytes = dir.read("titles.odg");
        standard_titles(&bytes, &source, side, "Intake");

        let mut back = opened(&path);
        assert_eq!(info(&mut back, &[harbor, reed]), before);
        let reopened_size = run(&mut back, "sheet.cell", size_cell);
        assert_eq!(reopened_size["from"], inherited["from"], "the title still inherits its size");
        assert_eq!(reopened_size["value"], inherited["value"]);
        run(&mut back, "file.save", json!({}));
        assert_eq!(content_of(&dir.read("titles.odg")), content_of(&bytes));

        // A length-changing edit of this carried run is saved: the file reopens with exactly the edited title and the other strip as it
        // was, as the same-length edit below does. Undo restores the title.
        run(&mut back, "shape.set_text", json!({"id":harbor,"text":"Ready"}));
        run(&mut back, "file.save", json!({}));
        standard_titles(&dir.read("titles.odg"), &source, side, "Ready");
        let mut ready = opened(&path);
        let mut want_ready = before.clone();
        want_ready[0]["title"] = json!("Ready");
        assert_eq!(info(&mut ready, &[harbor, reed]), want_ready);
        run(&mut back, "edit.undo", json!({}));

        run(&mut back, "shape.set_text", json!({"id":harbor,"text":"Pickup"}));
        run(&mut back, "file.save", json!({}));
        standard_titles(&dir.read("titles.odg"), &source, side, "Pickup");
        let mut edited = opened(&path);
        let mut want = before;
        want[0]["title"] = json!("Pickup");
        assert_eq!(info(&mut edited, &[harbor, reed]), want);
    }
}

#[test]
fn the_title_uses_the_drawings_style_size_and_a_formatted_run_keeps_its_own_size() {
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({}));
    run(&mut s, "sheet.set_cell", json!({"style":0,"cell":"Char.Size","formula":"9 pt"}));
    let gate = drop_shape(&mut s, "rectangle", 2.0, 6.0);
    run(&mut s, "shape.set_text", json!({"id":gate,"text":"Gate"}));
    let harbor = add_container(&mut s, json!({"ids":[gate],"style":"harbor-hinge","heading":"Intake"}));
    run(&mut s, "text.format", json!({"ids":[harbor],"start":2,"end":6,"size":15}));
    let dir = Dir::new();
    run(&mut s, "file.save_as", json!({"path":dir.path("size.odg")}));
    let bytes = without_extension_attributes(&dir.read("size.odg"));
    assert!(near(span_size(&bytes, "In"), 9.0));
    assert!(near(span_size(&bytes, "take"), 15.0));
}

// ------------------------------------------------------------------------------------------------------------------ held text geometry

/// The composed shape the three vectors share: a 5.08 by 10.16 cm custom shape (2 by
/// 4 in), no flips, one paragraph Intake, and a held `draw:enhanced-geometry` whose view box is 21600 square. `areas` is its
/// `draw:text-areas` (one rectangle, two, or none) and `turn` its held `draw:text-rotate-angle` (30 degrees, or none).
fn held_element(areas: Option<&str>, turn: Option<&str>) -> String {
    let areas = areas.map(|a| format!(" draw:text-areas=\"{a}\"")).unwrap_or_default();
    let turn = turn.map(|t| format!(" draw:text-rotate-angle=\"{t}\"")).unwrap_or_default();
    format!(
        r#"<draw:custom-shape draw:style-name="gr1" draw:text-style-name="P1" draw:layer="layout" draw:name="S" xml:id="s" draw:id="s" svg:width="5.08cm" svg:height="10.16cm" svg:x="3cm" svg:y="3cm"><text:p>Intake</text:p><draw:enhanced-geometry svg:viewBox="0 0 21600 21600" draw:type="non-primitive" draw:enhanced-path="M 0 0 L 21600 0 21600 21600 0 21600 0 0 Z N"{areas}{turn}/></draw:custom-shape>"#
    )
}

/// The `draw:enhanced-geometry` element of a shape or of `content.xml`, as held or as written.
fn geometry(text: &str) -> &str {
    let start = text.find("<draw:enhanced-geometry ").expect("a geometry element");
    let rest = &text[start..];
    let end = rest.find("/>").expect("the element's end") + 2;
    &rest[..end]
}

/// The two edits of the vectors, through the same commands a person uses: `TxtWidth` 1.5 in and `TxtAngle` 60 degrees.
fn edit_text_block(s: &mut Session, id: u32) {
    run(s, "sheet.set_cell", json!({"id": id, "cell": "TxtWidth", "formula": "1.5 in"}));
    run(s, "sheet.set_cell", json!({"id": id, "cell": "TxtAngle", "formula": "60 deg"}));
}

/// A cell of a shape of an opened drawing, resolved under the page's own `ID` (a drawing read from an `.odg` numbers
/// its pages from 0, so the test's own `num` of page 1 does not find them).
fn cell_num(s: &Session, id: u32, name: &str) -> f64 {
    let d = doc(s);
    let page = d.pages.iter().find(|p| !p.background).expect("a page").id;
    let at = d.find_shape(Owner::Page(page), id).unwrap_or_else(|| panic!("no shape {id} on page {page}"));
    let found = Resolver::new(d).resolve(&SheetRef::Shape(at), &CellAddr::direct(name)).unwrap_or_else(|| panic!("shape {id} has no {name}"));
    found.value.cell.and_then(|c| c.value.as_ref()).and_then(|v| v.number()).unwrap_or_else(|| panic!("shape {id}: {name} holds no number"))
}

/// The text block and turn the reader gives a shape, as the vectors measure them: `TxtWidth` in inches and `TxtAngle` in
/// degrees.
fn block(s: &Session, id: u32) -> (f64, f64) {
    (cell_num(s, id, "TxtWidth"), cell_num(s, id, "TxtAngle").to_degrees())
}

/// Asserts a shape's text block width and turn, to a millionth, as the vectors give them.
#[track_caller]
fn assert_block(s: &Session, id: u32, width: f64, turn: f64, what: &str) {
    let (w, t) = block(s, id);
    assert!(near(w, width), "{what}: TxtWidth is {w}, expected {width}");
    assert!(near(t, turn), "{what}: TxtAngle is {t} degrees, expected {turn}");
}

/// **The model writer.** The shape is read as an `.odg`, sent through `.diacraft` (so that no package is there to
/// splice into), the two text-block cells are edited and the drawing is saved as a new `.odg`. The held `draw:text-areas`
/// is kept as read, the turn is written as the session's, and the reopened cells are the session's. Variants: two rectangles
/// (both kept), no text area, no held turn, only `TxtWidth`, and no edit (the element byte for byte as held).
#[test]
fn v116_the_model_writer_keeps_the_held_text_area_and_writes_the_sessions_turn() {
    for areas in ["0 5400 21600 16200", "0 5400 21600 16200 5400 0 16200 21600"] {
        let held = held_element(Some(areas), Some("30"));
        let held_geometry = geometry(&held).to_owned();
        let want = held_geometry.replace("draw:text-rotate-angle=\"30\"", "draw:text-rotate-angle=\"60\"");
        let dir = Dir::new();
        let mut s = open_by("model", &dir, &held);
        let id = the_shape(&s);
        assert_block(&s, id, 2.0, 30.0, &format!("{areas}: the held rectangle and turn"));
        assert!(near(cell_num(&s, id, "TxtHeight"), 2.0), "{areas}: the held block's height");
        assert!(near(cell_num(&s, id, "TxtPinX"), 1.0), "{areas}: the held block's pin");
        assert!(near(cell_num(&s, id, "TxtPinY"), 2.0), "{areas}: the held block's pin");
        edit_text_block(&mut s, id);
        let Saved::File(again, bytes) = save_and_reopen(&mut s, &dir, "out.odg") else { panic!("{areas}: the model writer refused the two edits") };
        let content = content_of(&bytes);
        let written = geometry(&content);
        assert_eq!(written, want, "{areas}: the held element and the session's turn");
        assert_eq!(written.matches("draw:text-rotate-angle=").count(), 1, "{areas}: one turn");
        assert_block(&again, the_shape(&again), 1.5, 60.0, &format!("{areas}: the reopened session"));
        let plain = opened(&dir.write("plain.odg", &without_extension_attributes(&bytes)));
        assert_block(&plain, the_shape(&plain), 2.0, 60.0, &format!("{areas}: read without DiaCraft's data"));
    }
    // With no `draw:text-areas` held: none is written, and the turn is added as 60.
    let held = held_element(None, Some("30"));
    let dir = Dir::new();
    let mut s = open_by("model", &dir, &held);
    let id = the_shape(&s);
    edit_text_block(&mut s, id);
    let Saved::File(_, bytes) = save_and_reopen(&mut s, &dir, "out.odg") else { panic!("no area: the save was refused") };
    let written = geometry(&content_of(&bytes)).to_owned();
    assert!(!written.contains("draw:text-areas="), "no area is written: {written}");
    assert_eq!(written.matches("draw:text-rotate-angle=\"60\"").count(), 1, "{written}");
    // With no `draw:text-rotate-angle` held: it is added as 60.
    let held = held_element(Some("0 5400 21600 16200"), None);
    let want = geometry(&held).replacen("/>", " draw:text-rotate-angle=\"60\"/>", 1);
    let dir = Dir::new();
    let mut s = open_by("model", &dir, &held);
    let id = the_shape(&s);
    edit_text_block(&mut s, id);
    let Saved::File(_, bytes) = save_and_reopen(&mut s, &dir, "out.odg") else { panic!("no turn: the save was refused") };
    assert_eq!(geometry(&content_of(&bytes)), want.as_str(), "the held area and the added turn");
    // With only the `TxtWidth` edit, or no edit: the element byte for byte as held.
    for edit_width in [false, true] {
        let held = held_element(Some("0 5400 21600 16200"), Some("30"));
        let want = geometry(&held).to_owned();
        let dir = Dir::new();
        let mut s = open_by("model", &dir, &held);
        let id = the_shape(&s);
        if edit_width {
            run(&mut s, "sheet.set_cell", json!({"id": id, "cell": "TxtWidth", "formula": "1.5 in"}));
        }
        let Saved::File(_, bytes) = save_and_reopen(&mut s, &dir, "out.odg") else { panic!("edit {edit_width}: the save was refused") };
        assert_eq!(geometry(&content_of(&bytes)), want, "edit {edit_width}: the held element");
    }
}

/// **The splice writer, one rectangle.** The package is opened, the two text-block cells are edited and nothing else is,
/// and the drawing is saved in place, then saved as a new `.odg` from an opened package. Both files hold the held
/// `draw:enhanced-geometry` byte for byte (`draw:text-areas` and the held 30 degree turn) and carry the edits in tier 2.
/// Variants: no held area, no held turn, and a save in place that only replaces the characters.
#[test]
fn v117_the_splice_writer_keeps_the_held_geometry_byte_for_byte() {
    let held = held_element(Some("0 5400 21600 16200"), Some("30"));
    let want = geometry(&held).to_owned();
    // Save in place.
    let dir = Dir::new();
    let mut s = open_by("splice", &dir, &held);
    let id = the_shape(&s);
    edit_text_block(&mut s, id);
    run(&mut s, "file.save", json!({}));
    let in_place = dir.read("a.odg");
    assert_eq!(geometry(&content_of(&in_place)), want, "the save in place");
    let again = opened(&dir.path("a.odg"));
    assert_block(&again, the_shape(&again), 1.5, 60.0, "the reopened session");
    let plain = opened(&dir.write("plain.odg", &without_extension_attributes(&in_place)));
    assert_block(&plain, the_shape(&plain), 2.0, 30.0, "read without DiaCraft's data");
    // Save As of an opened `.odg`: the same held element.
    let dir = Dir::new();
    let mut s = open_by("splice", &dir, &held);
    let id = the_shape(&s);
    edit_text_block(&mut s, id);
    let Saved::File(again, bytes) = save_and_reopen(&mut s, &dir, "out.odg") else { panic!("the Save As was refused") };
    assert_eq!(geometry(&content_of(&bytes)), want, "the Save As");
    assert_block(&again, the_shape(&again), 1.5, 60.0, "the Save As reopened");
    // With no `draw:text-areas` or no `draw:text-rotate-angle` held: the attribute is still absent.
    for (areas, turn) in [(None, Some("30")), (Some("0 5400 21600 16200"), None)] {
        let held = held_element(areas, turn);
        let want = geometry(&held).to_owned();
        let dir = Dir::new();
        let mut s = open_by("splice", &dir, &held);
        let id = the_shape(&s);
        edit_text_block(&mut s, id);
        run(&mut s, "file.save", json!({}));
        let written = geometry(&content_of(&dir.read("a.odg"))).to_owned();
        assert_eq!(written, want, "{areas:?} {turn:?}: the held element stays as read");
        assert_eq!(written.contains("draw:text-areas="), areas.is_some(), "{written}");
        assert_eq!(written.contains("draw:text-rotate-angle="), turn.is_some(), "{written}");
    }
    // A save in place that only replaces the characters also leaves the element byte for byte as read.
    let dir = Dir::new();
    let mut s = open_by("splice", &dir, &held_element(Some("0 5400 21600 16200"), Some("30")));
    let id = the_shape(&s);
    run(&mut s, "shape.set_text", json!({"id": id, "text": "Pickup"}));
    run(&mut s, "file.save", json!({}));
    assert_eq!(geometry(&content_of(&dir.read("a.odg"))), want, "the characters-only save");
}

/// **The splice writer, two rectangles.** As V117, but the held element has two `draw:text-areas` rectangles, the
/// second the one ODF uses for vertical writing. The written attribute's text is byte for byte as held, both rectangles
/// included, and the turn stays 30. A reopen reads the first rectangle only, so it cannot prove the second survived: the
/// comparison of the markup does. The vector claims nothing about how another program lays the second rectangle out.
#[test]
fn v118_the_splice_writer_keeps_both_text_rectangles_byte_for_byte() {
    let areas = "0 5400 21600 16200 5400 0 16200 21600";
    let held = held_element(Some(areas), Some("30"));
    let want = geometry(&held).to_owned();
    // Save in place.
    let dir = Dir::new();
    let mut s = open_by("splice", &dir, &held);
    let id = the_shape(&s);
    edit_text_block(&mut s, id);
    run(&mut s, "file.save", json!({}));
    let in_place = dir.read("a.odg");
    let written = geometry(&content_of(&in_place)).to_owned();
    assert_eq!(written, want, "the save in place");
    assert!(written.contains(&format!("draw:text-areas=\"{areas}\"")), "both rectangles: {written}");
    assert_eq!(written.matches("draw:text-rotate-angle=").count(), 1, "one turn: {written}");
    assert!(written.contains("draw:text-rotate-angle=\"30\""), "the held turn: {written}");
    let again = opened(&dir.path("a.odg"));
    assert_block(&again, the_shape(&again), 1.5, 60.0, "the reopened session");
    // Read without DiaCraft's data: the first rectangle gives the block (2 by 2 in); the second gives no cell.
    let plain = opened(&dir.write("plain.odg", &without_extension_attributes(&in_place)));
    let shape = the_shape(&plain);
    assert_block(&plain, shape, 2.0, 30.0, "the first rectangle and the held turn");
    assert!(near(cell_num(&plain, shape, "TxtHeight"), 2.0), "the second rectangle is not read: its height is 4 in");
    // Save As of an opened `.odg`.
    let dir = Dir::new();
    let mut s = open_by("splice", &dir, &held);
    let id = the_shape(&s);
    edit_text_block(&mut s, id);
    let Saved::File(again, bytes) = save_and_reopen(&mut s, &dir, "out.odg") else { panic!("the Save As was refused") };
    let written = geometry(&content_of(&bytes)).to_owned();
    assert_eq!(written, want, "the Save As");
    assert_block(&again, the_shape(&again), 1.5, 60.0, "the Save As reopened");
}
