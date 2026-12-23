//! A flip made in a session on an opened `.odg` is saved into the file (the bullet on flips), with the engine's connectors, routes, groups and undo.
//! The vectors are; the writer's own vectors are in the `odg` crate (`write_splice_flip.rs`). `ODGSPLICEFLIP_OUT` names a folder into which the
//! files are written, for a look by LibreOffice (headless).

use diacraft_doc::{Document, Shape};
use diacraft_engine::Session;
use serde_json::json;

use crate::io::formats::odgfile::odg_file::{assert_saves_again_as_no_edit, save};
use crate::run;
use crate::support::odg_build::{Dir, Drawing, content_of, id_of, open_bytes_in, open_drawing, read_back};

/// A graphic style that says nothing of `draw:auto-grow-height` (the builder's `gr1` does, and hides a frame fitted to its text).
const GR9: &str = r##"<style:style style:name="gr9" style:family="graphic"><style:graphic-properties draw:fill="solid" draw:fill-color="#3465a4" draw:stroke="solid" svg:stroke-color="#000000"/></style:style>"##;

fn drawing(shapes: &str) -> Drawing {
    let mut d = Drawing::new();
    d.auto.push_str(GR9);
    d.page(shapes)
}

/// `R`, a `draw:rect` a connector `C` is glued to at its right middle, and `S`, a rectangle on the same style.
fn rect_and_connector() -> String {
    r#"<draw:rect draw:style-name="gr9" draw:text-style-name="P1" draw:layer="layout" draw:name="R" xml:id="r" draw:id="r" svg:x="3cm" svg:y="3cm" svg:width="4cm" svg:height="2cm"><text:p>A</text:p></draw:rect><draw:rect draw:style-name="gr9" draw:layer="layout" draw:name="S" svg:x="3cm" svg:y="8cm" svg:width="4cm" svg:height="2cm"/><draw:connector draw:style-name="gr9" draw:layer="layout" draw:name="C" svg:x1="12cm" svg:y1="4cm" svg:x2="7cm" svg:y2="4cm" draw:end-shape="r" draw:end-glue-point="1" svg:d="M 12000 4000 L 7000 4000" svg:viewBox="0 0 12001 4001"><text:p/></draw:connector>"#.to_owned()
}

fn connector(doc: &Document) -> &Shape {
    doc.pages.get(0).unwrap().shapes.iter().find(|s| s.sheet.cell("BeginX").is_some()).unwrap()
}

fn n(shape: &Shape, name: &str) -> f64 {
    shape.sheet.cell(name).and_then(|c| c.value.as_ref()?.number()).unwrap_or(0.0)
}

fn shape<'a>(doc: &'a Document, name: &str) -> &'a Shape {
    doc.pages.get(0).unwrap().shapes.iter().find(|s| s.name_u.as_deref() == Some(name)).unwrap_or_else(|| panic!("no {name}"))
}

fn ends(doc: &Document) -> [f64; 4] {
    let c = connector(doc);
    ["BeginX", "BeginY", "EndX", "EndY"].map(|name| n(c, name))
}

#[track_caller]
fn same_numbers(a: &[f64], b: &[f64], what: &str) {
    for (x, y) in a.iter().zip(b) {
        assert!((x - y).abs() < 1e-6, "{what}: {a:?} against {b:?}");
    }
}

fn element<'a>(content: &'a str, name: &str) -> &'a str {
    let at = content.find(&format!(" draw:name=\"{name}\"")).unwrap_or_else(|| panic!("no element {name}: {content}"));
    let from = content[..at].rfind("<draw:").unwrap();
    let tag: String = content[from + 1..].chars().take_while(|c| !c.is_whitespace() && *c != '>' && *c != '/').collect();
    let open_end = from + content[from..].find('>').unwrap() + 1;
    if content[..open_end].ends_with("/>") {
        return &content[from..open_end];
    }
    let close = format!("</{tag}>");
    &content[from..from + content[from..].find(&close).unwrap() + close.len()]
}

fn keep_for_a_look(name: &str, bytes: &[u8]) {
    if let Ok(folder) = std::env::var("ODGSPLICEFLIP_OUT") {
        std::fs::write(std::path::Path::new(&folder).join(name), bytes).unwrap();
    }
}

/// A save that must be an edit with nothing to say, the file read again.
#[track_caller]
fn saved(dir: &Dir, s: &mut Session) -> (Vec<u8>, Document) {
    let done = save(s);
    assert_eq!(done["edited"], true, "{done}");
    assert_eq!(done["warning_count"], 0, "{done}");
    let bytes = dir.read("a.odg");
    let (doc, report) = read_back(&bytes);
    assert!(report.warnings.is_empty(), "{:?}", report.warnings);
    (bytes, doc)
}

fn flip(s: &mut Session, id: u32, axis: &str) {
    run(s, "shape.flip", json!({ "ids": [id], "axis": axis }));
}

#[test]
fn v122_a_flip_of_a_rectangle_with_a_glued_connector_ends_it_where_the_session_does_and_an_undo_saves_as_no_edit() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &drawing(&rect_and_connector()));
    let r = id_of(s.document().unwrap(), 0, "R");
    keep_for_a_look("v122e_before.odg", &dir.read("a.odg"));

    flip(&mut s, r, "horizontal");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(save(&mut s)["edited"], false, "the undo saves as no edit");

    flip(&mut s, r, "horizontal");
    let session = s.document().unwrap().clone();
    let (bytes, read) = saved(&dir, &mut s);
    keep_for_a_look("v122e.odg", &bytes);
    let content = content_of(&bytes);
    let rect = element(&content, "R");
    assert!(rect.starts_with("<draw:custom-shape ") && rect.contains("draw:mirror-horizontal=\"true\""), "{rect}");
    let line = element(&content, "C");
    assert!(line.contains("draw:end-glue-point=\"3\""), "{line}");
    same_numbers(&ends(&session), &ends(&read), "the ends the file reads");
    // The session ends the connector on the right middle of R, which the flip put on the page's left.
    let rect_pin = n(shape(&session, "R"), "PinX");
    let half = n(shape(&session, "R"), "Width") / 2.0;
    same_numbers(&[ends(&session)[2]], &[rect_pin - half], "the end is at the left side");
    assert_eq!(n(shape(&read, "R"), "FlipX"), 1.0);
    assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");

    // An undo of a flip the file holds is a flip back, written into the file too: the connector's glue id is the fixed map's again.
    run(&mut s, "edit.undo", json!({}));
    let session = s.document().unwrap().clone();
    let (bytes, read) = saved(&dir, &mut s);
    keep_for_a_look("v122e_back.odg", &bytes);
    let content = content_of(&bytes);
    assert!(element(&content, "C").contains("draw:end-glue-point=\"1\""), "{content}");
    assert_eq!(n(shape(&read, "R"), "FlipX"), 0.0);
    same_numbers(&ends(&session), &ends(&read), "the ends after the flip back");
}

#[test]
fn v126_a_flip_of_a_connector_of_the_file_writes_its_ends_where_the_session_has_them() {
    let dir = Dir::new();
    let line = r#"<draw:connector draw:style-name="gr9" draw:layer="layout" draw:name="C" svg:x1="2cm" svg:y1="2cm" svg:x2="6cm" svg:y2="4cm" svg:d="M 2000 2000 L 6000 4000" svg:viewBox="0 0 6001 4001"><text:p/></draw:connector>"#;
    for axis in ["horizontal", "vertical"] {
        let mut s = open_drawing(&dir, &drawing(line));
        let id = connector(s.document().unwrap()).id;
        let before = ends(s.document().unwrap());
        flip(&mut s, id, axis);
        let session = s.document().unwrap().clone();
        assert_ne!(ends(&session), before, "the flip moves the ends");
        let (_, read) = saved(&dir, &mut s);
        same_numbers(&ends(&session), &ends(&read), axis);
        assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
    }
}

#[test]
fn v125_a_flip_of_a_group_of_the_file_writes_its_members_mirrored_and_its_turn_in_its_entry() {
    let dir = Dir::new();
    let shapes = r#"<draw:custom-shape draw:style-name="gr9" draw:layer="layout" draw:name="T" svg:x="3cm" svg:y="3cm" svg:width="4cm" svg:height="2cm"><text:p/><draw:enhanced-geometry svg:viewBox="0 0 21600 21600" draw:type="non-primitive" draw:enhanced-path="M 0 21600 L 21600 21600 0 0 Z N"/></draw:custom-shape><draw:rect draw:style-name="gr9" draw:layer="layout" draw:name="B" svg:x="3cm" svg:y="7cm" svg:width="4cm" svg:height="2cm"/>"#;
    let mut s = open_drawing(&dir, &drawing(&format!("<draw:g draw:name=\"K\">{shapes}</draw:g>")));
    let group = s.document().unwrap().pages.get(0).unwrap().shapes.iter().find(|x| !x.children.is_empty()).unwrap().id;
    flip(&mut s, group, "vertical");
    let (bytes, read) = saved(&dir, &mut s);
    keep_for_a_look("v125e.odg", &bytes);
    let content = content_of(&bytes);
    assert!(element(&content, "T").contains("draw:mirror-vertical=\"true\""), "{content}");
    let group = read.pages.get(0).unwrap().shapes.iter().find(|x| !x.children.is_empty()).unwrap();
    assert_eq!(n(group, "FlipY"), 1.0);
    let member = group.children.iter().find(|c| c.name_u.as_deref() == Some("T")).unwrap();
    assert_eq!((n(member, "FlipX"), n(member, "FlipY"), n(member, "Angle")), (0.0, 0.0, 0.0));
    assert!(
        diacraft_odg::Package::read(&bytes, &diacraft_odg::Limits::default())
            .unwrap()
            .part("DiaCraft/document.xml")
            .is_some_and(|d| String::from_utf8_lossy(d).contains("turn=\"0 0 1\""))
    );
    assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
}

/// A rectangle flipped in a file that binds the drawing namespace to another prefix is saved into the file with no warning, as the file with the usual prefix is.
#[test]
fn a_flipped_rectangle_is_saved_whatever_prefix_the_file_uses() {
    let body = r#"<draw:rect draw:style-name="gr9" draw:layer="layout" draw:name="R" svg:x="3cm" svg:y="3cm" svg:width="4cm" svg:height="2cm"/>"#;
    let usual = String::from_utf8(drawing(body).flat_bytes()).unwrap();
    let other = usual.replace("xmlns:draw=", "xmlns:d=").replace("<draw:", "<d:").replace("</draw:", "</d:").replace(" draw:", " d:");
    for (what, text) in [("the usual prefix", usual), ("another prefix", other)] {
        let dir = Dir::new();
        let mut s = open_bytes_in(&dir, "a.fodg", text.as_bytes());
        let r = id_of(s.document().unwrap(), 0, "R");
        flip(&mut s, r, "horizontal");
        let said = run(&mut s, "file.save", json!({ "force": true }));
        assert_eq!(said["warning_count"], 0, "{what}: {said}");
    }
}

#[test]
fn a_link_and_a_comment_on_a_rewritten_rectangle_stay_with_it() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &drawing(&rect_and_connector()));
    let r = id_of(s.document().unwrap(), 0, "R");
    run(&mut s, "hyperlink.add", json!({ "ids": [r], "links": [{ "address": "https://example.org/" }] }));
    run(&mut s, "comment.add", json!({ "id": r, "text": "note" }));
    save(&mut s);
    flip(&mut s, r, "horizontal");
    let (_, read) = saved(&dir, &mut s);
    let rect = shape(&read, "R");
    assert!(
        rect.sheet.sections.iter().any(|s| s.name.as_str() == "Hyperlink"),
        "the link: {:?}",
        rect.sheet.sections.iter().map(|s| s.name.as_str()).collect::<Vec<_>>()
    );
    assert_eq!(read.comments.iter().filter(|c| c.shape == Some(rect.id)).count(), 1, "the comment is on the shape");
}
