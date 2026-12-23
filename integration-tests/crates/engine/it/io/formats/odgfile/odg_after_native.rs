//! What a drawing says in an `.odg` file made after a trip through another file type (a `.diacraft` file kept in between): every cell, layer and title is there for a program that reads
//! ODF's own markup alone, and the save writes a drawing that holds such a thing. The files of other programs are written here from the ODF standard.

use diacraft_engine::Session;
use diacraft_testkit::package::{PageSpec, VsdxBuilder, shape_with};
use serde_json::{Value, json};

use crate::support::native_common::opened;
use crate::support::odg_build::{Dir, Drawing, content_of, frame_of, open_bytes_in, open_drawing, rect, same_frame, without_ours};
use crate::{blank_session, run};

/// The common styles of a drawing, a graphic one and a paragraph one, as a shape of it may name either directly.
const NAMED_COMMON: &str = r##"<style:style style:name="standard" style:family="graphic"><style:graphic-properties draw:fill="solid" draw:fill-color="#ff0000"/></style:style><style:style style:name="Std" style:family="paragraph"><style:paragraph-properties fo:text-align="center"/></style:style>"##;

/// `s` saved as `name` in `dir`, and the file opened in a session of its own: the answer of the save, and that session.
fn trip(s: &mut Session, dir: &Dir, name: &str) -> (Value, Session) {
    let saved = run(s, "file.save_as", json!({ "path": dir.path(name) }));
    (saved, opened(&dir.path(name)))
}

/// A shape drawn with `tool` through `points` (inches) on page 1.
fn drawn(s: &mut Session, tool: &str, points: &[[f64; 2]]) -> u64 {
    run(s, "shape.draw", json!({ "page": 1, "tool": tool, "points": points }))["id"].as_u64().unwrap()
}

/// A VSDX drawing opened from `a.vsdx` of `dir`: one shape, linked to the style sheet of `ID` 3, which names itself as `names` (attributes of the element, as written).
fn with_style(dir: &Dir, names: &str) -> Session {
    let style = format!(r#"<StyleSheet ID="3" {names} LineStyle="0" FillStyle="0" TextStyle="0"><Cell N="LineWeight" V="0.02"/></StyleSheet>"#);
    let cells = r#"<Cell N="PinX" V="3"/><Cell N="PinY" V="4"/><Cell N="Width" V="2"/><Cell N="Height" V="1"/>"#;
    let shape = shape_with(1, r#" LineStyle="3" FillStyle="3" TextStyle="3""#, cells);
    let sheet = r#"<Cell N="PageWidth" V="8.5"/><Cell N="PageHeight" V="11"/>"#;
    let bytes = VsdxBuilder::new().more_styles(&style).page(PageSpec::new(1, "Page-1").shapes(&shape).sheet(sheet)).build();
    open_bytes_in(dir, "a.vsdx", &bytes)
}

/// What the cell `cell` of shape `id` on page 1 comes to.
fn value(s: &mut Session, id: u64, cell: &str) -> Value {
    run(s, "sheet.cell", json!({ "id": id, "page": 1, "cell": cell }))["value"].clone()
}

/// A colour set on a shape that came from an `.odg` is the `draw:fill-color` of its style, whichever file the drawing went through before: no other program reads DiaCraft's own cells.
#[test]
fn a_fill_set_after_a_visit_to_a_native_file_is_the_odf_fill_colour() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &Drawing::new().page(&rect("Box", (1.0, 1.0, 3.0, 2.0), "")));
    let (_, mut native) = trip(&mut s, &dir, "b.diacraft");
    let page = native.document().unwrap().pages.get(0).unwrap().id;
    run(&mut native, "shape.format", json!({ "ids": [1], "page": page, "fill": "#0000ff" }));
    let (saved, mut back) = trip(&mut native, &dir, "c.odg");
    let content = content_of(&dir.read("c.odg"));
    assert!(content.contains(r##"draw:fill-color="#0000ff""##), "warnings {}: {content}", saved["warnings"]);
    // DiaCraft's own reading has the cell as the drawing held it, in its own letters.
    let fill = |s: &mut Session| {
        let page = s.document().unwrap().pages.get(0).unwrap().id;
        run(s, "sheet.cell", json!({ "id": 1, "page": page, "cell": "FillForegnd" }))["value"].clone()
    };
    assert_eq!(fill(&mut back), fill(&mut native));
}

/// No attribute of ODF says how clear a text is: the row rides in DiaCraft's own data, also when that cell is all the row holds.
#[test]
fn the_transparency_of_a_text_comes_back_from_an_odg() {
    let dir = Dir::new();
    let mut s = blank_session();
    let id = drawn(&mut s, "rectangle", &[[1.0, 1.0], [3.0, 2.0]]);
    run(&mut s, "shape.set_text", json!({ "id": id, "text": "Words" }));
    run(&mut s, "text.format", json!({ "ids": [id], "transparency": 50 }));
    let (saved, mut back) = trip(&mut s, &dir, "a.odg");
    assert_eq!(value(&mut back, id, "Char.ColorTrans"), value(&mut s, id, "Char.ColorTrans"), "the save's warnings: {}", saved["warnings"]);
}

/// The same for the other cells of a text that ODF has no attribute for, a paragraph's and a run's, each the only cell of its row.
#[test]
fn the_cells_of_a_text_that_odf_has_no_attribute_for_come_back_from_an_odg() {
    for (cell, formula) in [("Char.ComplexScriptSize", "14 pt"), ("Para.TextPosAfterBullet", "0.25 in"), ("Para.LocalizeBulletFont", "1")] {
        let dir = Dir::new();
        let mut s = blank_session();
        let id = drawn(&mut s, "rectangle", &[[1.0, 1.0], [3.0, 2.0]]);
        run(&mut s, "shape.set_text", json!({ "id": id, "text": "Words" }));
        run(&mut s, "sheet.set_cell", json!({ "id": id, "page": 1, "cell": cell, "formula": formula }));
        let (saved, mut back) = trip(&mut s, &dir, "a.odg");
        assert_eq!(value(&mut back, id, cell), value(&mut s, id, cell), "{cell}: the save's warnings: {}", saved["warnings"]);
    }
}

/// A shape put on a layer the drawing did not have names it in `draw:layer` (the layer row), also when the drawing went through a native file first.
#[test]
fn a_shape_put_on_a_new_layer_after_a_visit_to_a_native_file_names_that_layer() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &Drawing::new().page(&rect("Box", (1.0, 1.0, 3.0, 2.0), "")));
    let (_, mut native) = trip(&mut s, &dir, "b.diacraft");
    let page = native.document().unwrap().pages.get(0).unwrap().id;
    run(&mut native, "layer.add", json!({ "page": page, "name": "New" }));
    run(&mut native, "layer.assign", json!({ "page": page, "ids": [1], "layers": ["New"] }));
    let (saved, _) = trip(&mut native, &dir, "c.odg");
    let content = content_of(&dir.read("c.odg"));
    assert!(content.contains(r#"draw:layer="New""#), "warnings {}: {content}", saved["warnings"]);
}

/// A layer's name is its `name` attribute of the drawing namespace only: a shape put on a new layer names it, though a layer of the file holds the same word in an attribute of
/// another namespace.
#[test]
fn an_attribute_of_another_namespace_on_a_layer_is_not_its_name() {
    let dir = Dir::new();
    let flat = String::from_utf8(Drawing::new().page(&rect("Box", (1.0, 1.0, 3.0, 2.0), "")).flat_bytes()).unwrap();
    let flat =
        flat.replacen(r#"<draw:layer draw:name="background"/>"#, r#"<draw:layer xmlns:x="urn:example:x" draw:name="background" x:name="New"/>"#, 1);
    let mut s = open_bytes_in(&dir, "a.fodg", flat.as_bytes());
    let (_, mut native) = trip(&mut s, &dir, "b.diacraft");
    let page = native.document().unwrap().pages.get(0).unwrap().id;
    run(&mut native, "layer.add", json!({ "page": page, "name": "New" }));
    run(&mut native, "layer.assign", json!({ "page": page, "ids": [1], "layers": ["New"] }));
    let (saved, _) = trip(&mut native, &dir, "c.odg");
    let content = content_of(&dir.read("c.odg"));
    assert!(content.contains(r#"draw:layer="New""#), "warnings {}: {content}", saved["warnings"]);
}

/// A page's size may be a formula: the `.odg` holds what it comes to in the page's attributes, and the formula in DiaCraft's own data.
#[test]
fn a_page_whose_width_is_a_formula_is_saved_as_an_odg() {
    let dir = Dir::new();
    let mut s = blank_session();
    run(&mut s, "sheet.set_cell", json!({ "page": 1, "cell": "PageWidth", "formula": "8 in+0.5 in" }));
    let saved = s.execute("file.save_as", &json!({ "path": dir.path("a.odg") }));
    assert!(saved.is_ok(), "{}", saved.unwrap_err());
}

/// What the cell `cell` of page 1 comes to and holds.
fn page_value(s: &mut Session, cell: &str) -> (Value, Value) {
    let said = run(s, "sheet.cell", json!({ "page": 1, "cell": cell }));
    (said["value"].clone(), said["formula"].clone())
}

/// A page's layout holds values: a formula of its size is written as what it came to, in the `.odg` made of the drawing and in one saved into. DiaCraft's data holds none of the
/// layout's cells (the document file), so the number is what comes back.
#[test]
fn a_page_whose_size_is_a_formula_comes_back_as_its_value_from_an_odg() {
    let dir = Dir::new();
    let mut s = blank_session();
    run(&mut s, "sheet.set_cell", json!({ "page": 1, "cell": "PageWidth", "formula": "8 in+0.5 in" }));
    let wanted = page_value(&mut s, "PageWidth").0;
    let (saved, mut back) = trip(&mut s, &dir, "a.odg");
    assert_eq!(page_value(&mut back, "PageWidth").0, wanted, "the save's warnings: {}", saved["warnings"]);
    run(&mut back, "sheet.set_cell", json!({ "page": 1, "cell": "PageHeight", "formula": "10 in+1 in" }));
    let wanted = page_value(&mut back, "PageHeight").0;
    let saved = run(&mut back, "file.save", json!({}));
    let mut again = opened(&dir.path("a.odg"));
    assert_eq!(page_value(&mut again, "PageHeight").0, wanted, "the save's warnings: {}", saved["warnings"]);
}

/// A page with a formula of its size, added to an opened `.odg`, is saved into that file.
#[test]
fn a_page_of_a_formula_added_to_an_opened_odg_is_saved_into_it() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &Drawing::new().page(&rect("Box", (1.0, 1.0, 3.0, 2.0), "")));
    let page = s.document().unwrap().pages.get(0).unwrap().id;
    run(&mut s, "page.duplicate", json!({ "id": page }));
    let added = s.document().unwrap().pages.get(1).unwrap().id;
    run(&mut s, "sheet.set_cell", json!({ "page": added, "cell": "PageWidth", "formula": "8 in+0.5 in" }));
    let saved = s.execute("file.save", &json!({}));
    assert!(saved.is_ok(), "{}", saved.unwrap_err());
}

/// The title of a group is in the file, so the save does not say that it was left out.
#[test]
fn a_groups_title_that_is_written_is_not_said_to_be_left_out() {
    let boxes = format!("{}{}", rect("One", (1.0, 1.0, 3.0, 2.0), ""), rect("Two", (6.0, 1.0, 3.0, 2.0), ""));
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &Drawing::new().page(&format!(r#"<draw:g draw:name="Pair"><svg:title>Pumps</svg:title>{boxes}</draw:g>"#)));
    let (_, mut native) = trip(&mut s, &dir, "b.diacraft");
    let (saved, _) = trip(&mut native, &dir, "c.odg");
    assert!(content_of(&dir.read("c.odg")).contains("<svg:title>Pumps</svg:title>"), "the title is in the file");
    assert_eq!(saved["warnings"], json!([]));
}

/// A page with no background, copied after the drawing went from an `.odg` through a native file: the drawing can still be saved as an `.odg`.
#[test]
fn a_page_copied_after_a_visit_to_a_native_file_is_saved_as_an_odg() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &Drawing::new().page(&rect("Box", (1.0, 1.0, 3.0, 2.0), "")));
    let (_, mut native) = trip(&mut s, &dir, "b.diacraft");
    let page = native.document().unwrap().pages.get(0).unwrap().id;
    run(&mut native, "page.duplicate", json!({ "id": page }));
    let saved = native.execute("file.save_as", &json!({ "path": dir.path("c.odg") }));
    assert!(saved.is_ok(), "{}", saved.unwrap_err());
}

/// What shape `id` of the first page looks like, as `shape.formatting` gives it: the fill, the line and the line's weight.
fn look(s: &mut Session) -> [Value; 3] {
    let page = s.document().unwrap().pages.get(0).unwrap().id;
    let seen = run(s, "shape.formatting", json!({ "ids": [1], "page": page }))["shapes"][0].clone();
    ["fill", "line", "weight"].map(|key| seen[key].clone())
}

/// Another program reads the ODF markup alone: after a few edits, made in the opened `.odg` or after a visit to a native file, it shows the same colours, place and words.
#[test]
fn another_program_reads_the_edits_of_a_drawing_from_the_odf_markup_alone() {
    for through_a_native_file in [false, true] {
        let dir = Dir::new();
        let mut s = open_drawing(&dir, &Drawing::new().page(&rect("Box", (1.0, 1.0, 3.0, 2.0), "Old")));
        if through_a_native_file {
            s = trip(&mut s, &dir, "b.diacraft").1;
        }
        let page = s.document().unwrap().pages.get(0).unwrap().id;
        run(&mut s, "shape.format", json!({ "ids": [1], "page": page, "fill": "#0000ff", "line": "#ff0000", "weight": 4 }));
        run(&mut s, "shape.set_text", json!({ "id": 1, "page": page, "text": "Words" }));
        run(&mut s, "shape.move", json!({ "ids": [1], "page": page, "dx": 0.5, "dy": 0.5 }));
        run(&mut s, "file.save_as", json!({ "path": dir.path("c.odg") }));
        let plain = without_ours(&dir.read("c.odg"));
        let content = content_of(&plain);
        assert!(!content.contains("diacraft:"), "{content}");
        assert!(content.contains("Words") && !content.contains("Old"), "{content}");
        let mut read = open_bytes_in(&dir, "plain.odg", &plain);
        let how = if through_a_native_file { "after a native file" } else { "in the opened file" };
        assert_eq!(look(&mut read), look(&mut s), "{how}: {content}");
        same_frame(frame_of(s.document().unwrap(), 0, "Box"), frame_of(read.document().unwrap(), 0, "Box"), how);
    }
}

/// A style sheet of a VSDX file may lack a `Name`, a `NameU` or both: the `.odg` holds it under a name made for it, the save says what it says of a style sheet with both, and the style sheet comes back
/// with the names it had.
#[test]
fn a_style_sheet_that_lacks_a_name_is_saved_into_an_odg_and_comes_back_without_it() {
    let both = {
        let dir = Dir::new();
        let mut s = with_style(&dir, r#"Name="Plain" NameU="Plain""#);
        trip(&mut s, &dir, "a.odg").0["warnings"].clone()
    };
    for (attributes, names) in [(r#"NameU="Plain""#, (None, Some("Plain"))), (r#"Name="Plain""#, (Some("Plain"), None)), ("", (None, None))] {
        let dir = Dir::new();
        let mut s = with_style(&dir, attributes);
        let (saved, back) = trip(&mut s, &dir, "a.odg");
        assert_eq!(saved["warnings"], both, "{attributes}");
        let styles = &back.document().unwrap().styles;
        let style = styles.iter().find(|style| style.id == 3).expect("the style sheet is in the file");
        assert_eq!((style.name.as_deref(), style.name_u.as_deref()), names, "{attributes}");
    }
}

/// Two shapes that name a common style directly are written with styles of names of their own: an automatic style of the common one's name would stand in front of it, and the file
/// made after a `.diacraft` file would read one shape as a copy of the other.
#[test]
fn shapes_that_name_a_common_style_are_written_with_no_style_of_its_name() {
    let shapes = r#"<draw:rect draw:style-name="standard" draw:name="One" svg:x="1cm" svg:y="1cm" svg:width="3cm" svg:height="2cm"><text:p>a</text:p></draw:rect><draw:rect draw:style-name="standard" draw:name="Two" svg:x="6cm" svg:y="1cm" svg:width="3cm" svg:height="2cm"/>"#;
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &Drawing::new().common(NAMED_COMMON).page(shapes));
    let (_, mut native) = trip(&mut s, &dir, "b.diacraft");
    run(&mut native, "file.save_as", json!({ "path": dir.path("c.odg") }));
    let content = content_of(&dir.read("c.odg"));
    assert!(!content.contains(r#"style:name="standard""#), "an automatic style has the name of the common style: {content}");
    let mut back = blank_session();
    let opening = run(&mut back, "file.open", json!({ "path": dir.path("c.odg") }));
    let ids: Vec<u32> = back.document().unwrap().pages.get(0).unwrap().shapes.iter().map(|shape| shape.id).collect();
    assert_eq!(ids, [1, 2], "{}", opening["file"]["warnings"]);
    assert_eq!(opening["file"]["warnings"], json!([]));
    let fill = |s: &mut Session, id: u32| {
        let page = s.document().unwrap().pages.get(0).unwrap().id;
        run(s, "shape.formatting", json!({ "ids": [id], "page": page }))["shapes"][0]["fill"].clone()
    };
    for id in ids {
        assert_eq!(fill(&mut back, id), fill(&mut s, id), "{content}");
    }
}
