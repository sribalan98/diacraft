//! The flips a save into an opened `.odg` writes of captions, dimension lines, text boxes that hold more, empty elements, flipped plain elements and 3-D scenes, made by
//! the session's own commands, with connectors, groups, undo and a reopened file (the bullet on flips, item 6). The writer's own vectors are in the `odg`
//! crate (`write_splice_flip2.rs`). `ODGSPLICEFLIP_OUT` names a folder into which the files are written, for a look by LibreOffice (headless).

use diacraft_doc::{Document, Shape};
use diacraft_engine::Session;
use serde_json::json;

use crate::io::formats::odgfile::odg_file::{assert_saves_again_as_no_edit, refused, save};
use crate::run;
use crate::support::odg_build::{Dir, Drawing, content_of, id_of, open_bytes_in, open_drawing, read_back};

const GR9: &str = r##"<style:style style:name="gr9" style:family="graphic"><style:graphic-properties draw:fill="solid" draw:fill-color="#3465a4" draw:stroke="solid" svg:stroke-color="#000000"/></style:style>"##;

const CAPTION: &str = r#"<draw:caption draw:style-name="gr9" draw:layer="layout" draw:name="Q" xml:id="q" draw:id="q" svg:x="1in" svg:y="2in" svg:width="2in" svg:height="1in" draw:caption-point-x="-0.5in" draw:caption-point-y="2in"><text:p>c</text:p></draw:caption>"#;

const MEASURE: &str = r#"<draw:measure draw:style-name="gr9" draw:layer="layout" draw:name="M" svg:x1="1in" svg:y1="3in" svg:x2="3in" svg:y2="3in"><text:p/></draw:measure>"#;

const MAPPED: &str = r#"<draw:frame draw:style-name="gr9" draw:layer="layout" draw:name="Q" xml:id="q" draw:id="q" svg:x="3cm" svg:y="3cm" svg:width="4cm" svg:height="2cm"><draw:text-box><text:p>T</text:p></draw:text-box><draw:image-map><draw:area-rectangle svg:x="0cm" svg:y="0cm" svg:width="1cm" svg:height="1cm" xlink:href="https://example.org/" xlink:type="simple"/></draw:image-map></draw:frame>"#;

const SCENE: &str = r##"<dr3d:scene draw:style-name="gr9" draw:layer="layout" draw:name="Z" svg:x="1in" svg:y="2in" svg:width="2.5in" svg:height="2.5in" dr3d:projection="parallel" dr3d:shade-mode="flat" dr3d:transform="rotatex (0.3)"><dr3d:light dr3d:diffuse-color="#ffffff" dr3d:direction="(0 0 1)" dr3d:enabled="true"/><dr3d:extrude draw:style-name="gr9" svg:viewBox="0 0 3000 2000" svg:d="M0 0 L0 2000 3000 2000 Z"/></dr3d:scene>"##;

fn drawing(shapes: &str) -> Drawing {
    let mut d = Drawing::new();
    d.auto.push_str(GR9);
    d.page(shapes)
}

/// A connector from the right of the page glued to the point 1 of the shape `q`.
fn connector() -> &'static str {
    r#"<draw:connector draw:style-name="gr9" draw:layer="layout" draw:name="C" svg:x1="12cm" svg:y1="4cm" svg:x2="7cm" svg:y2="4cm" draw:end-shape="q" draw:end-glue-point="1" svg:d="M 12000 4000 L 7000 4000" svg:viewBox="0 0 12001 4001"><text:p/></draw:connector>"#
}

fn n(shape: &Shape, name: &str) -> f64 {
    shape.sheet.cell(name).and_then(|c| c.value.as_ref()?.number()).unwrap_or(0.0)
}

fn shape<'a>(doc: &'a Document, name: &str) -> &'a Shape {
    doc.pages.get(0).unwrap().shapes.iter().find(|s| s.name_u.as_deref() == Some(name)).unwrap_or_else(|| panic!("no {name}"))
}

fn line_ends(shape: &Shape) -> [f64; 4] {
    ["BeginX", "BeginY", "EndX", "EndY"].map(|name| n(shape, name))
}

#[track_caller]
fn same_numbers(a: &[f64], b: &[f64], what: &str) {
    for (x, y) in a.iter().zip(b) {
        assert!((x - y).abs() < 1e-4, "{what}: {a:?} against {b:?}");
    }
}

fn element<'a>(content: &'a str, name: &str) -> &'a str {
    let at = content.find(&format!(" draw:name=\"{name}\"")).unwrap_or_else(|| panic!("no element {name}: {content}"));
    let from = content[..at].rfind('<').unwrap();
    let tag: String = content[from + 1..].chars().take_while(|c| !c.is_whitespace() && *c != '>' && *c != '/').collect();
    let open_end = from + content[from..].find('>').unwrap() + 1;
    if content[..open_end].ends_with("/>") {
        return &content[from..open_end];
    }
    let close = format!("</{tag}>");
    &content[from..from + content[from..].find(&close).unwrap() + close.len()]
}

/// The value of the attribute `name` in the first start tag of `element`.
fn attribute<'a>(element: &'a str, name: &str) -> Option<&'a str> {
    let tag = &element[..element.find('>').unwrap()];
    let from = tag.find(&format!(" {name}=\""))? + name.len() + 3;
    Some(&tag[from..from + tag[from..].find('"').unwrap()])
}

fn keep_for_a_look(name: &str, bytes: &[u8]) {
    if let Ok(folder) = std::env::var("ODGSPLICEFLIP_OUT") {
        std::fs::write(std::path::Path::new(&folder).join(name), bytes).unwrap();
    }
}

/// A save that must be an edit, the file read again with no warning that the file as it was does not read with.
#[track_caller]
fn saved(dir: &Dir, s: &mut Session, name: &str, was: &[u8]) -> (Vec<u8>, Document) {
    let done = save(s);
    assert_eq!(done["edited"], true, "{done}");
    let bytes = dir.read(name);
    let (doc, report) = read_back(&bytes);
    assert_eq!(format!("{:?}", report.warnings), format!("{:?}", read_back(was).1.warnings));
    (bytes, doc)
}

fn flip(s: &mut Session, id: u32, axis: &str) {
    run(s, "shape.flip", json!({ "ids": [id], "axis": axis }));
}

fn id(s: &Session, name: &str) -> u32 {
    id_of(s.document().unwrap(), 0, name)
}

#[test]
fn v129_v131_a_flipped_caption_and_a_flipped_mapped_text_box_keep_their_connector_where_the_session_has_it_through_a_reopen() {
    for (what, markup) in [("caption", CAPTION), ("mapped", MAPPED)] {
        for axis in ["horizontal", "vertical"] {
            let what = format!("{what} {axis}");
            let dir = Dir::new();
            let mut s = open_drawing(&dir, &drawing(&format!("{markup}{}", connector())));
            let before = dir.read("a.odg");
            let q = id(&s, "Q");
            flip(&mut s, q, axis);
            run(&mut s, "edit.undo", json!({}));
            assert_eq!(save(&mut s)["edited"], false, "{what}: the undo saves as no edit");

            flip(&mut s, q, axis);
            let session = s.document().unwrap().clone();
            let (bytes, read) = saved(&dir, &mut s, "a.odg", &before);
            keep_for_a_look(&format!("e_{}.odg", what.replace(' ', "_")), &bytes);
            same_numbers(&line_ends(shape(&session, "C")), &line_ends(shape(&read, "C")), &what);
            for cell in ["FlipX", "FlipY", "PinX", "PinY"] {
                same_numbers(&[n(shape(&session, "Q"), cell)], &[n(shape(&read, "Q"), cell)], &format!("{what} {cell}"));
            }
            let content = content_of(&bytes);
            let glued = attribute(element(&content, "C"), "draw:end-glue-point");
            assert_eq!(glued, Some(if axis == "horizontal" { "3" } else { "1" }), "{what}: {content}");
            assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");

            // Reopened, flipped back and saved: the element and the glue are the file's first again.
            let mut s = open_bytes_in(&dir, "b.odg", &bytes);
            let q = id(&s, "Q");
            flip(&mut s, q, axis);
            let session = s.document().unwrap().clone();
            let (back, read) = saved(&dir, &mut s, "b.odg", &before);
            same_numbers(&line_ends(shape(&session, "C")), &line_ends(shape(&read, "C")), &format!("{what}: back"));
            let content = content_of(&back);
            assert_eq!(attribute(element(&content, "C"), "draw:end-glue-point"), Some("1"), "{what}: {content}");
            let first = content_of(&before);
            for name in ["draw:caption-point-x", "draw:caption-point-y", "svg:x", "svg:y"] {
                assert_eq!(attribute(element(&content, "Q"), name), attribute(element(&first, "Q"), name), "{what}: {name}");
            }
            assert_eq!((n(shape(&read, "Q"), "FlipX"), n(shape(&read, "Q"), "FlipY")), (0.0, 0.0), "{what}");
        }
    }
}

/// `shape.flip` of a line moves its ends (it sets no flip cell); the `FlipX` and `FlipY` of the sheet set no end. Each is made, saved, undone by making it again after a reopen, and saved. (The
/// line is slanted: a level one is not changed by a vertical flip.)
#[test]
fn v130_a_flipped_dimension_line_reads_back_where_the_session_has_it_through_a_reopen() {
    let slanted = MEASURE.replace("svg:y2=\"3in\"", "svg:y2=\"4in\"");
    for (what, cell) in [("horizontal", None), ("vertical", None), ("FlipY", Some("FlipY")), ("FlipX", Some("FlipX"))] {
        let made = |s: &mut Session, on: bool| {
            let m = id(s, "M");
            match cell {
                Some(cell) => {
                    run(s, "sheet.set_cell", json!({ "id": m, "cell": cell, "formula": if on { "1" } else { "0" } }));
                }
                None => flip(s, m, what),
            }
        };
        let dir = Dir::new();
        let mut s = open_drawing(&dir, &drawing(&slanted));
        let before = dir.read("a.odg");
        made(&mut s, true);
        let session = s.document().unwrap().clone();
        let (bytes, read) = saved(&dir, &mut s, "a.odg", &before);
        keep_for_a_look(&format!("e_measure_{what}.odg"), &bytes);
        same_numbers(&line_ends(shape(&session, "M")), &line_ends(shape(&read, "M")), what);
        for name in ["FlipX", "FlipY", "Angle", "PinX", "PinY"] {
            same_numbers(&[n(shape(&session, "M"), name)], &[n(shape(&read, "M"), name)], &format!("{what} {name}"));
        }
        assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");

        let mut s = open_bytes_in(&dir, "b.odg", &bytes);
        made(&mut s, false);
        let session = s.document().unwrap().clone();
        let (_, read) = saved(&dir, &mut s, "b.odg", &before);
        same_numbers(&line_ends(shape(&session, "M")), &line_ends(shape(&read, "M")), &format!("{what}: back"));
        for name in ["FlipX", "FlipY", "Angle"] {
            same_numbers(&[n(shape(&session, "M"), name)], &[n(shape(&read, "M"), name)], &format!("{what}: back {name}"));
        }
        assert_saves_again_as_no_edit(&dir, &mut s, "b.odg");
    }
}

#[test]
fn v130_v129_a_flipped_group_holding_a_dimension_line_and_a_caption_reads_back_where_the_session_has_it() {
    for axis in ["horizontal", "vertical"] {
        let dir = Dir::new();
        let mut s = open_drawing(&dir, &drawing(&format!("<draw:g draw:name=\"K\">{MEASURE}{CAPTION}</draw:g>")));
        let before = dir.read("a.odg");
        let group = s.document().unwrap().pages.get(0).unwrap().shapes.iter().find(|x| !x.children.is_empty()).unwrap().id;
        flip(&mut s, group, axis);
        let session = s.document().unwrap().clone();
        let (bytes, read) = saved(&dir, &mut s, "a.odg", &before);
        keep_for_a_look(&format!("e_group_{axis}.odg"), &bytes);
        let member = |doc: &Document, name: &str| {
            let group = doc.pages.get(0).unwrap().shapes.iter().find(|x| !x.children.is_empty()).unwrap();
            group.children.iter().find(|c| c.name_u.as_deref() == Some(name)).unwrap().as_ref().clone()
        };
        same_numbers(&line_ends(&member(&session, "M")), &line_ends(&member(&read, "M")), axis);
        for cell in ["FlipX", "FlipY", "PinX", "PinY"] {
            same_numbers(&[n(&member(&session, "Q"), cell)], &[n(&member(&read, "Q"), cell)], &format!("{axis} {cell}"));
        }
        assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
    }
}

#[test]
fn v132_a_flip_and_a_text_given_to_an_empty_rectangle_are_saved_together() {
    let dir = Dir::new();
    let empty = r#"<draw:rect draw:style-name="gr9" draw:layer="layout" draw:name="R" svg:x="3cm" svg:y="3cm" svg:width="4cm" svg:height="2cm"/>"#;
    let mut s = open_drawing(&dir, &drawing(empty));
    let before = dir.read("a.odg");
    let r = id(&s, "R");
    flip(&mut s, r, "horizontal");
    run(&mut s, "shape.set_text", json!({ "id": r, "text": "NEW\nTWO" }));
    run(&mut s, "shape.alt_text", json!({ "id": r, "title": "Pump" }));
    let (bytes, read) = saved(&dir, &mut s, "a.odg", &before);
    keep_for_a_look("e_empty.odg", &bytes);
    let content = content_of(&bytes);
    let made = element(&content, "R");
    let at = |needle: &str| made.find(needle).unwrap_or_else(|| panic!("no {needle}: {made}"));
    assert!(at("<svg:title") < at("NEW") && at("NEW") < at("TWO") && at("TWO") < at("<draw:enhanced-geometry"), "{made}");
    assert_eq!(n(shape(&read, "R"), "FlipX"), 1.0);
    assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
}

#[test]
fn v134_a_rotation_of_a_plain_rectangle_its_transform_flips_is_saved() {
    let dir = Dir::new();
    let flipped = r#"<draw:rect draw:style-name="gr9" draw:layer="layout" draw:name="R" svg:width="2in" svg:height="1in" draw:transform="scale (1 -1) translate (1in 3in)"/>"#;
    let mut s = open_drawing(&dir, &drawing(flipped));
    let before = dir.read("a.odg");
    let r = id(&s, "R");
    run(&mut s, "shape.rotate", json!({ "ids": [r], "angle": 30 }));
    let session = s.document().unwrap().clone();
    let (bytes, read) = saved(&dir, &mut s, "a.odg", &before);
    keep_for_a_look("e_v134.odg", &bytes);
    let content = content_of(&bytes);
    assert!(attribute(element(&content, "R"), "draw:transform").is_some_and(|t| t.starts_with("scale (1 -1) rotate (")), "{content}");
    for cell in ["FlipX", "FlipY", "Angle", "PinX", "PinY"] {
        same_numbers(&[n(shape(&session, "R"), cell)], &[n(shape(&read, "R"), cell)], cell);
    }
    assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
}

#[test]
fn v135_a_flip_of_an_embedded_object_is_refused_in_words_and_its_undo_saves_as_no_edit() {
    let dir = Dir::new();
    let object = r#"<draw:frame draw:style-name="gr9" draw:layer="layout" draw:name="O" svg:x="1cm" svg:y="1cm" svg:width="3cm" svg:height="2cm"><draw:object xlink:href="./Object 1" xlink:type="simple" xlink:show="embed" xlink:actuate="onLoad"/></draw:frame>"#;
    let mut s = open_drawing(&dir, &drawing(object));
    let o = id(&s, "O");
    flip(&mut s, o, "horizontal");
    let words = refused(&mut s);
    assert!(words.contains("a flip of an embedded object, a table or a form control"), "{words}");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(save(&mut s)["edited"], false);
}

#[test]
fn v136_a_flipped_3_d_scene_is_saved_with_its_mirror_and_flipped_back_after_a_reopen() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &drawing(SCENE));
    let before = dir.read("a.odg");
    let z = id(&s, "Z");
    flip(&mut s, z, "horizontal");
    let (bytes, read) = saved(&dir, &mut s, "a.odg", &before);
    keep_for_a_look("e_scene.odg", &bytes);
    let content = content_of(&bytes);
    assert_eq!(attribute(element(&content, "Z"), "dr3d:transform"), Some("rotatex (0.3) scale (-1 1 1)"), "{content}");
    assert_eq!(n(shape(&read, "Z"), "FlipX"), 1.0);
    assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");

    let mut s = open_bytes_in(&dir, "b.odg", &bytes);
    let z = id(&s, "Z");
    flip(&mut s, z, "horizontal");
    let (back, read) = saved(&dir, &mut s, "b.odg", &before);
    assert_eq!(attribute(element(&content_of(&back), "Z"), "dr3d:transform"), Some("rotatex (0.3)"));
    assert_eq!(n(shape(&read, "Z"), "FlipX"), 0.0);
}
