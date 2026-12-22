//! The private `RGB(r,g,b)` formulas of `FillForegnd` and `LineColor`, carried in an `.odg` beside the colour the
//! style's attribute says, survive a save with no edit and never outlive a colour that is written anew.
//!
//! The reader keeps the carried cells and their fingerprints, and the writer carries a shape's cells into the file it saves. The copy
//! the engine hands the writer asks the file's per-cell fingerprint first (`PageShapes::native_cell_is`): when the file's own attribute already says
//! that value, the formula is the file's and is left, with its fingerprint; a colour the file does not say is the person's, and the writer takes a
//! constant so that the attribute is written.

use diacraft_container::Limits;
use diacraft_container::zip::{Archive, ArchiveWriter, Method};
use diacraft_doc::{Document, Shape};
use serde_json::{Value, json};

use crate::draw::shapes::edit::drop_shape;
use crate::run;
use crate::support::native_common::{Dir, opened, pinned};

const FILL_FORMULA: &str = "RGB(17,34,51)";
const FILL_VALUE: &str = "#112233";
const LINE_FORMULA: &str = "RGB(68,85,102)";
const LINE_VALUE: &str = "#445566";

/// The shape of the fixture that carries the two colour cells: the only shape of the page.
fn shape(doc: &Document) -> &Shape {
    doc.pages.iter().flat_map(|p| p.shapes.iter()).find(|s| s.sheet.cell("FillForegnd").is_some()).expect("the fixture holds the coloured shape")
}

/// The formula and the value of `FillForegnd` and `LineColor` of the shape.
fn colours(doc: &Document) -> [(Option<String>, Option<String>); 2] {
    let shape = shape(doc);
    ["FillForegnd", "LineColor"].map(|name| {
        let cell = shape.sheet.cell(name);
        (cell.and_then(|c| c.formula.text()).map(str::to_owned), cell.and_then(|c| c.value.as_ref()).map(|v| v.text().to_ascii_lowercase()))
    })
}

/// The `content.xml` of a package.
fn content(bytes: &[u8]) -> String {
    let mut archive = Archive::read(bytes, &Limits::default()).expect("a package");
    let at = archive.position("content.xml").expect("content.xml");
    let mut work = diacraft_container::Work::default();
    String::from_utf8(archive.inflate(at, &mut work).expect("content.xml inflates")).expect("content.xml is UTF-8")
}

/// The package with `content.xml`'s `from` replaced by `to`, every other entry kept as it was.
fn with_content(bytes: &[u8], from: &str, to: &str) -> Vec<u8> {
    let mut archive = Archive::read(bytes, &Limits::default()).expect("a package");
    let mut out = ArchiveWriter::new();
    let mut work = diacraft_container::Work::default();
    for at in 0..archive.entries().len() {
        let name = archive.entries()[at].written_name().to_owned();
        let mut data = archive.inflate(at, &mut work).expect("an entry inflates");
        if name == "content.xml" {
            let text = String::from_utf8(data).expect("content.xml is UTF-8");
            assert!(text.contains(from), "the package says {from}");
            data = text.replace(from, to).into_bytes();
        }
        let method = if name == "mimetype" { Method::Stored } else { Method::Deflated };
        out.add(&name, &data, method).expect("the entry is written");
    }
    out.finish().expect("the package is written")
}

/// A minimal DiaCraft drawing saved by the `.odg` model writer: one rectangle, its fill and line two fixed colours, so the file carries
/// `RGB(17,34,51)` for the fill and `RGB(68,85,102)` for the line beside `#112233` and `#445566`. The writer makes the fingerprints of the cells
/// from the attributes it writes.
fn fixture() -> Vec<u8> {
    let mut s = pinned();
    let id = drop_shape(&mut s, "rectangle", 3.0, 3.0);
    run(&mut s, "shape.format", json!({ "ids": [id], "fill": FILL_VALUE, "line": LINE_VALUE }));
    let written = diacraft_odg::write_with(s.document().unwrap(), None, &diacraft_odg::WriteOptions::default()).expect("the fixture is written");
    let doc = diacraft_odg::read(&written.bytes, &diacraft_odg::Limits::default()).expect("the fixture reads").0;
    assert_eq!(
        colours(&doc),
        [(Some(FILL_FORMULA.to_owned()), Some(FILL_VALUE.to_owned())), (Some(LINE_FORMULA.to_owned()), Some(LINE_VALUE.to_owned()))],
        "the fixture carries both private formulas"
    );
    written.bytes
}

/// What the file says of the two colours: the formulas and values the reader gives, and the standard attributes and the carried cells and
/// their fingerprints in `content.xml`.
fn assert_file_colours(bytes: &[u8], fill_formula: Option<&str>, line_formula: Option<&str>, fill_value: &str, line_value: &str) -> String {
    let doc = diacraft_odg::read(bytes, &diacraft_odg::Limits::default()).expect("the file reads").0;
    assert_eq!(
        colours(&doc),
        [(fill_formula.map(str::to_owned), Some(fill_value.to_owned())), (line_formula.map(str::to_owned), Some(line_value.to_owned())),],
        "the formulas and the cached colours the reader gives"
    );
    let xml = content(bytes);
    assert!(xml.contains(&format!("draw:fill-color=\"{fill_value}\"")), "the standard fill attribute: {xml}");
    assert!(xml.contains(&format!("svg:stroke-color=\"{line_value}\"")), "the standard line attribute: {xml}");
    xml
}

/// The fixture carries both formulas and both fingerprints, and so does every save with no edit: two cycles of open and save in place.
#[test]
fn a_colour_cells_private_formulas_survive_two_saves_with_no_edit() {
    let dir = Dir::new();
    let mut bytes = fixture();
    let first = assert_file_colours(&bytes, Some(FILL_FORMULA), Some(LINE_FORMULA), FILL_VALUE, LINE_VALUE);
    assert!(first.contains("fp-c-FillForegnd=\""), "the fixture fingerprints the fill: {first}");
    assert!(first.contains("fp-c-LineColor=\""), "the fixture fingerprints the line: {first}");
    for cycle in 1..=2 {
        let path = dir.write("colours.odg", &bytes);
        let mut s = opened(&path);
        assert_eq!(
            colours(s.document().unwrap()),
            [(Some(FILL_FORMULA.to_owned()), Some(FILL_VALUE.to_owned())), (Some(LINE_FORMULA.to_owned()), Some(LINE_VALUE.to_owned()))],
            "cycle {cycle}: the formulas read back before the save"
        );
        let said: Value = run(&mut s, "file.save", json!({}));
        bytes = dir.read("colours.odg");
        let xml = assert_file_colours(&bytes, Some(FILL_FORMULA), Some(LINE_FORMULA), FILL_VALUE, LINE_VALUE);
        assert!(xml.contains("fp-c-FillForegnd=\""), "cycle {cycle}: the fill keeps its fingerprint: {said} {xml}");
        assert!(xml.contains("fp-c-LineColor=\""), "cycle {cycle}: the line keeps its fingerprint: {said} {xml}");
        // And the check after the save names nothing: the formulas are in the file.
        crate::io::check::save_check_odg_splice::names_nothing(&said).unwrap_or_else(|why| panic!("cycle {cycle}: {why}"));
    }
}

/// A colour DiaCraft writes anew is the attribute's, and no private formula or fingerprint of the colour it replaced survives.
#[test]
fn a_colour_diacraft_writes_anew_leaves_no_stale_private_formula() {
    let dir = Dir::new();
    let bytes = fixture();
    let path = dir.write("colours.odg", &bytes);
    let mut s = opened(&path);
    let id = shape(s.document().unwrap()).id;
    run(&mut s, "shape.format", json!({ "ids": [id], "fill": "#d81b60", "line": "#1b5e20" }));
    let said: Value = run(&mut s, "file.save", json!({}));
    let xml = assert_file_colours(&dir.read("colours.odg"), None, None, "#d81b60", "#1b5e20");
    assert!(!xml.contains(&format!("F=&quot;{FILL_FORMULA}&quot;")), "the old fill formula is gone: {said} {xml}");
    assert!(!xml.contains(&format!("F=&quot;{LINE_FORMULA}&quot;")), "the old line formula is gone: {said} {xml}");
    assert!(!xml.contains("fp-c-FillForegnd=\""), "the old fill fingerprint is gone: {said} {xml}");
    assert!(!xml.contains("fp-c-LineColor=\""), "the old line fingerprint is gone: {said} {xml}");
}

/// A colour another program writes into the package is the attribute's: the private formula the file still carries beside it is stale, and the
/// reader does not make it the model's. A save that rewrites the shape takes the stale formula and its fingerprint out of the file; the attribute
/// keeps the colour the other program wrote. The untouched line's formula, whose fingerprint still agrees, stays through the rewrite.
#[test]
fn a_colour_written_in_the_package_leaves_no_stale_private_formula() {
    let dir = Dir::new();
    let bytes = with_content(&fixture(), "draw:fill-color=\"#112233\"", "draw:fill-color=\"#00ff00\"");
    let path = dir.write("changed.odg", &bytes);
    let mut s = opened(&path);
    let doc = s.document().unwrap();
    assert_eq!(
        colours(doc),
        [(None, Some("#00ff00".to_owned())), (Some(LINE_FORMULA.to_owned()), Some(LINE_VALUE.to_owned()))],
        "the changed fill is the attribute's, the line keeps its private formula"
    );
    // A real edit of the line writes the shape again, and with it the style that still carries the stale fill cell.
    let id = shape(doc).id;
    run(&mut s, "shape.format", json!({ "ids": [id], "line": "#1b5e20" }));
    let said: Value = run(&mut s, "file.save", json!({}));
    let xml = assert_file_colours(&dir.read("changed.odg"), None, None, "#00ff00", "#1b5e20");
    assert!(!xml.contains(&format!("F=&quot;{FILL_FORMULA}&quot;")), "the stale fill formula is gone: {said} {xml}");
    assert!(!xml.contains(&format!("F=&quot;{LINE_FORMULA}&quot;")), "the line's old formula is gone: {said} {xml}");
    assert!(!xml.contains("fp-c-FillForegnd=\""), "the stale fill fingerprint is gone: {said} {xml}");
    assert!(!xml.contains("fp-c-LineColor=\""), "the line's old fingerprint is gone: {said} {xml}");
}
