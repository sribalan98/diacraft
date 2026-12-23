//! The bullet on objects written again through the session: the plain visit
//! (`.odg` to `.diacraft` to `.odg`) writes a callout, a dimension line, a 3-D scene and a text box beside an image map as their own elements, a form control as the stand-in with its note, and a
//! save into the file writes a duplicate of each of the first four as an element again, where an embedded object is still refused. The writer's own vectors are in the `odg` crate (`model_objects.rs`).

use diacraft_doc::{Document, Shape};
use serde_json::{Value, json};

use crate::io::formats::odgfile::odg_file::{refused, save};
use crate::run;
use crate::support::native_common::{Dir, opened};
use crate::support::odg_build::{Drawing, content_of, id_of};

/// A style that holds what no cell reads of a callout (`draw:caption-type`) and a dimension line (`draw:measure-align`), and the solid's own (`dr3d:edge-rounding`), which no shape names.
const GR9: &str = r##"<style:style style:name="gr9" style:family="graphic"><style:graphic-properties draw:fill="solid" draw:fill-color="#3465a4" draw:stroke="solid" svg:stroke-color="#000000" draw:caption-type="straight-line" draw:measure-align="automatic"/></style:style><style:style style:name="gr8" style:family="graphic"><style:graphic-properties draw:fill="solid" draw:fill-color="#cc0000" dr3d:edge-rounding="20%"/></style:style>"##;

const SHAPES: &str = concat!(
    r#"<draw:caption draw:style-name="gr9" draw:layer="layout" draw:name="Q" svg:x="1in" svg:y="2in" svg:width="2in" svg:height="1in" draw:caption-point-x="-0.5in" draw:caption-point-y="2in"><text:p>CAP</text:p></draw:caption>"#,
    r#"<draw:measure draw:style-name="gr9" draw:layer="layout" draw:name="M" svg:x1="1in" svg:y1="3in" svg:x2="3in" svg:y2="3in"><text:p/></draw:measure>"#,
    r##"<dr3d:scene draw:style-name="gr9" draw:layer="layout" draw:name="S" svg:x="5in" svg:y="2in" svg:width="2.5in" svg:height="2.5in" dr3d:projection="parallel" dr3d:shade-mode="flat" dr3d:transform="rotatex (0.3)"><dr3d:light dr3d:diffuse-color="#ffffff" dr3d:direction="(0 0 1)" dr3d:enabled="true"/><dr3d:extrude draw:style-name="gr8" svg:viewBox="0 0 3000 2000" svg:d="M0 0 L0 2000 3000 2000 Z"/></dr3d:scene>"##,
    r#"<draw:frame draw:style-name="gr9" draw:layer="layout" draw:name="F" svg:x="3cm" svg:y="12cm" svg:width="4cm" svg:height="2cm"><draw:text-box><text:p>T</text:p></draw:text-box><draw:image-map><draw:area-rectangle svg:x="0cm" svg:y="0cm" svg:width="1cm" svg:height="1cm" xlink:href="https://example.org/" xlink:type="simple"/></draw:image-map></draw:frame>"#,
    r#"<draw:control draw:style-name="gr9" draw:layer="controls" draw:name="C" draw:control="control1" svg:x="1cm" svg:y="16cm" svg:width="3cm" svg:height="1cm"/>"#
);

fn drawing() -> Vec<u8> {
    let mut d = Drawing::new();
    d.auto.push_str(GR9);
    d.page(SHAPES).bytes()
}

fn shape<'a>(doc: &'a Document, name: &str) -> &'a Shape {
    doc.pages.get(0).unwrap().shapes.iter().find(|s| s.name_u.as_deref() == Some(name)).unwrap_or_else(|| panic!("no {name}"))
}

/// What the plain visit writes: the `.odg` and what its save said.
fn visit() -> (String, Value) {
    let dir = Dir::new();
    dir.write("a.odg", &drawing());
    opened(&dir.path("a.odg")).execute("file.save_as", &json!({ "path": dir.path("b.diacraft") })).unwrap_or_else(|e| panic!("to .diacraft: {e}"));
    let said = opened(&dir.path("b.diacraft"))
        .execute("file.save_as", &json!({ "path": dir.path("c.odg") }))
        .unwrap_or_else(|e| panic!("back to .odg: {e}"));
    (content_of(&dir.read("c.odg")), said)
}

/// Through the session: each of the four is its own element after the visit, and the form control is the stand-in with the note `object_stand_in`.
#[test]
fn the_plain_visit_writes_a_callout_a_dimension_line_a_scene_and_a_text_box_beside_a_map_as_their_own_elements() {
    let (content, said) = visit();
    for element in ["<draw:caption ", "<draw:measure ", "<dr3d:scene ", "<draw:image-map>"] {
        assert!(content.contains(element), "{element}: {content}");
    }
    // The callout, the dimension line and the scene are no custom shapes: the one custom shape of the page is the control's stand-in.
    assert_eq!(content.matches("<draw:custom-shape ").count(), 1, "{content}");
    assert!(content.contains(r#"draw:caption-type="straight-line""#) && content.contains(r#"draw:measure-align="automatic""#), "{content}");
    assert_eq!(content.matches(r#"style:name="gr8""#).count(), 1, "the solid's style, once: {content}");
    let said = said.to_string();
    assert_eq!(said.matches("plain shape in its place").count(), 1, "one note, for the control: {said}");
}

/// V144 through the session: a duplicate of each of the four is an element again in a save into the file, `gr8` stays once, and a duplicate of a form control is refused as an object.
#[test]
fn a_duplicate_of_a_callout_a_dimension_line_a_scene_and_a_text_box_is_written_in_a_save_into_the_file() {
    let dir = Dir::new();
    dir.write("a.odg", &drawing());
    let mut s = opened(&dir.path("a.odg"));
    for name in ["Q", "M", "S", "F"] {
        let id = id_of(s.document().unwrap(), 0, name);
        run(&mut s, "shape.duplicate", json!({ "ids": [id] }));
    }
    let saved = save(&mut s);
    assert_eq!(saved["edited"], true, "{saved}");
    let content = content_of(&dir.read("a.odg"));
    assert_eq!(content.matches("<draw:caption ").count(), 2, "{content}");
    assert_eq!(content.matches("<draw:measure ").count(), 2, "{content}");
    assert_eq!(content.matches("<dr3d:scene ").count(), 2, "{content}");
    assert_eq!(content.matches("<draw:image-map>").count(), 2, "{content}");
    assert_eq!(content.matches(r#"style:name="gr8""#).count(), 1, "the solid's style, once: {content}");
    // The file reads again as the drawing, and saved again with no edit it is the file.
    let mut again = opened(&dir.path("a.odg"));
    let before = dir.read("a.odg");
    assert_eq!(save(&mut again)["edited"], false);
    assert_eq!(dir.read("a.odg"), before);
    assert_eq!(shape(again.document().unwrap(), "Q").sheet.cell("Width").and_then(|c| c.value.as_ref()?.number()), Some(2.0));
    // A form control is still an object a copy cannot carry.
    let c = id_of(again.document().unwrap(), 0, "C");
    run(&mut again, "shape.duplicate", json!({ "ids": [c] }));
    let said = refused(&mut again);
    assert!(said.contains("an object") && said.contains("not copied"), "{said}");
}
