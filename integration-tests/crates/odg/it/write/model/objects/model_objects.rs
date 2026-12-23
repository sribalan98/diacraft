//! **A copy of a drawing, and a new shape in a save into the file, write a callout, a dimension line, a 3-D scene and
//! a text box beside an image map or a contour as their own elements** (the bullet on objects written again; the vectors are), from the element
//! the reader holds in the shape's held `geometry` group. A form control, and an object whose element cannot say what the drawing holds, is a stand-in custom shape with the note
//! `object_stand_in` (the stand-in, in `model_standin.rs`).
//!
//! Every file made is held to the ODF 1.4 RelaxNG schema when `ODF_SCHEMA_RNG` names it (`model_safe::schema_errors`), and each copy is read again: it reads as the drawing, and a save of it into
//! the copy is no edit.

use std::collections::BTreeMap;
use std::sync::Arc;

use diacraft_doc::{Document, RawAttrs, Shape, Text, TextPart};
use diacraft_odg::{Limits, OriginalPackage, WriteOptions, Written, read, write_with};

use crate::support::drawing::Drawing;
use crate::write::model::plan::model_safe::schema_errors;
use crate::write::plan::write_core::{Open, num_of, open, part, real, shape_mut};
use crate::write::plan::write_splice_flip::{attr, connected, element, flips, id_of, keep_for_a_look, put, shape_named, start_tag, style};
use crate::write::plan::write_splice_flip2::{PLAIN_TRIANGLE, row, with_rows};

/// A style the callout names: its fill, and the properties of a callout (`draw:caption-type`, ODF 1.4 §20.153) that no cell reads.
const CAPTION_STYLE: &str = r##"<style:style style:name="gr1" style:family="graphic"><style:graphic-properties draw:fill="solid" draw:fill-color="#3465a4" draw:stroke="solid" svg:stroke-color="#000000" svg:stroke-width="0.05cm" draw:caption-type="straight-line"/></style:style>"##;

/// The callout: a frame 2 by 1 in at (1, 2) in, its point at (-0.5 in, 2 in) from the frame's top left, the words `CAP`.
const CAPTION: &str = r#"<draw:caption draw:style-name="gr1" draw:layer="layout" draw:name="Q" xml:id="q" draw:id="q" svg:x="1in" svg:y="2in" svg:width="2in" svg:height="1in" draw:caption-point-x="-0.5in" draw:caption-point-y="2in"><text:p>CAP</text:p></draw:caption>"#;

/// A style the dimension line names: its stroke, and the `draw:measure-align` no cell reads.
const MEASURE_STYLE: &str = r##"<style:style style:name="gr1" style:family="graphic"><style:graphic-properties draw:stroke="solid" svg:stroke-color="#000000" svg:stroke-width="0.05cm" draw:measure-align="automatic"/></style:style>"##;

/// The dimension line from (1 in, 3 in) to (3 in, 3 in).
const MEASURE: &str = r#"<draw:measure draw:style-name="gr1" draw:layer="layout" draw:name="M" svg:x1="1in" svg:y1="3in" svg:x2="3in" svg:y2="3in"><text:p/></draw:measure>"#;

/// The styles of the scene: its own, and the solid's, which no shape names (`gr2`).
const SCENE_STYLES: &str = r##"<style:style style:name="gr1" style:family="graphic"><style:graphic-properties draw:fill="solid" draw:fill-color="#3465a4" draw:stroke="solid" svg:stroke-color="#000000" svg:stroke-width="0.05cm"/></style:style><style:style style:name="gr2" style:family="graphic"><style:graphic-properties draw:fill="solid" draw:fill-color="#cc0000" dr3d:edge-rounding="20%"/></style:style>"##;

const MAP: &str = r#"<draw:image-map><draw:area-rectangle svg:x="0cm" svg:y="0cm" svg:width="1cm" svg:height="1cm" xlink:href="https://example.org/" xlink:type="simple"/></draw:image-map>"#;
const CONTOUR: &str = r#"<draw:contour-polygon svg:width="4cm" svg:height="2cm" svg:viewBox="0 0 4000 2000" draw:points="0,0 4000,0 4000,2000" draw:recreate-on-edit="false"/>"#;

const CONTROL: &str = r#"<draw:control draw:style-name="gr1" draw:layer="layout" draw:name="Q" draw:control="control1" svg:x="1cm" svg:y="1cm" svg:width="3cm" svg:height="1cm"/>"#;

/// The scene, its `dr3d:extrude` naming the style `gr2`.
fn scene() -> String {
    r##"<dr3d:scene draw:style-name="gr1" draw:layer="layout" draw:name="S" svg:x="1in" svg:y="2in" svg:width="2.5in" svg:height="2.5in" dr3d:projection="parallel" dr3d:shade-mode="flat" dr3d:transform="rotatex (0.3)"><dr3d:light dr3d:diffuse-color="#ffffff" dr3d:direction="(0 0 1)" dr3d:enabled="true"/><dr3d:extrude draw:style-name="gr2" svg:viewBox="0 0 3000 2000" svg:d="M0 0 L0 2000 3000 2000 Z"/></dr3d:scene>"##.to_owned()
}

/// The text box beside `more` (an image map or a contour), and a connector glued to its right middle point.
fn text_box(more: &str) -> String {
    format!(
        r#"<draw:frame draw:style-name="gr1" draw:layer="layout" draw:name="F" xml:id="f" draw:id="f" svg:x="3cm" svg:y="3cm" svg:width="4cm" svg:height="2cm"><draw:text-box><text:p>T</text:p></draw:text-box>{more}</draw:frame><draw:connector draw:style-name="gr1" draw:layer="layout" draw:name="C" svg:x1="12cm" svg:y1="4cm" svg:x2="7cm" svg:y2="4cm" draw:end-shape="f" draw:end-glue-point="1" svg:d="M 12000 4000 L 7000 4000" svg:viewBox="0 0 12001 4001"><text:p/></draw:connector>"#
    )
}

fn drawing_of(styles: &str, shapes: &str) -> Open {
    open(&Drawing::a4().auto(styles).page(shapes))
}

/// The copy of `doc` as a new drawing (Save As): held to the schema.
#[track_caller]
fn copy(doc: &Document, what: &str) -> Written {
    let written = write_with(doc, None, &WriteOptions::default()).unwrap_or_else(|e| panic!("{what}: the copy was refused: {e}"));
    keep_for_a_look(&format!("copy_{}.odg", what.replace(' ', "_")), &written.bytes);
    if let Some(checked) = schema_errors(&written.bytes, &format!("objects {what}")) {
        checked.unwrap_or_else(|e| panic!("{what}: not valid ODF 1.4:\n{e}\n{}", content(&written.bytes)));
    }
    written
}

fn content(bytes: &[u8]) -> String {
    part(bytes, "content.xml")
}

/// What a copy gives when it is read again, and **the check after the save**: the copy reads, a save of it into itself is no edit, and a copy of the copy writes the element `name` as it is.
#[track_caller]
fn read_again(written: &Written, name: &str, what: &str) -> (Document, diacraft_odg::ReadReport) {
    let (back, report) = read(&written.bytes, &Limits::default()).unwrap_or_else(|e| panic!("{what}: the copy did not read: {e}"));
    let again = write_with(&back, Some(&OriginalPackage { bytes: &written.bytes, index: &report.index }), &WriteOptions::default())
        .unwrap_or_else(|e| panic!("{what}: not saved again: {e}"));
    assert!(!again.edited && again.bytes == written.bytes, "{what}: the copy saved again into itself is no edit");
    let twice = copy(&back, &format!("{what} twice"));
    let (again_tag, first_tag) = (element(&content(&twice.bytes), name), element(&content(&written.bytes), name));
    assert_eq!(
        (attrs_of(start_tag(&again_tag)), inside(&again_tag)),
        (attrs_of(start_tag(&first_tag)), inside(&first_tag)),
        "{what}: a copy of the copy writes the element as it is"
    );
    (back, report)
}

/// The attributes of a start tag, by name.
fn attrs_of(tag: &str) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    let mut rest = &tag[tag.find(' ').unwrap_or(tag.len())..];
    while let Some(eq) = rest.find("=\"") {
        let name = rest[..eq].trim().to_owned();
        let tail = &rest[eq + 2..];
        let Some(end) = tail.find('"') else { break };
        out.insert(name, tail[..end].to_owned());
        rest = &tail[end + 1..];
    }
    out
}

/// What is between the start tag of `element` and its end tag.
fn inside(element: &str) -> &str {
    let from = start_tag(element).len();
    &element[from..element.rfind("</").unwrap_or(element.len())]
}

fn style_of(content: &str, name: &str) -> String {
    let e = element(content, name);
    style(content, &attr(start_tag(&e), "draw:style-name").expect("a style"))
}

fn numbers(shape: &Shape, names: &[&str]) -> Vec<f64> {
    names.iter().map(|name| num_of(shape, name)).collect()
}

/// The shape as the drawing has it: the cells that give its place, its size, its turn and its flips are the same in the copy.
#[track_caller]
fn same_shape(a: &Document, b: &Document, name: &str, what: &str) {
    let cells = ["PinX", "PinY", "Width", "Height", "Angle", "FlipX", "FlipY"];
    let (x, y) = (numbers(shape_named(a, name), &cells), numbers(shape_named(b, name), &cells));
    for ((x, y), cell) in x.iter().zip(&y).zip(cells) {
        assert!((x - y).abs() < 1e-9, "{what}: {cell} was {x} and is {y}");
    }
}

// ---- V137: a callout ----------------------------------------------------------------------------------------------------------------------------------------

#[test]
fn v137_a_copy_of_a_callout_is_a_caption_with_its_frame_its_point_its_words_and_its_style() {
    let o = drawing_of(CAPTION_STYLE, CAPTION);
    let written = copy(&o.doc, "callout");
    let text = content(&written.bytes);
    let q = element(&text, "Q");
    assert!(q.starts_with("<draw:caption "), "{q}");
    assert!(!text.contains("<draw:custom-shape"), "a custom shape in its place fails: {text}");
    let attrs = attrs_of(start_tag(&q));
    for (name, want) in [
        ("svg:x", "1in"),
        ("svg:y", "2in"),
        ("svg:width", "2in"),
        ("svg:height", "1in"),
        ("draw:caption-point-x", "-0.5in"),
        ("draw:caption-point-y", "2in"),
    ] {
        assert_eq!(attrs.get(name).map(String::as_str), Some(want), "{name}: {q}");
    }
    assert_eq!(attrs.get("draw:transform"), None, "{q}");
    assert!(inside(&q).contains("<text:p>CAP</text:p>"), "{q}");
    assert!(style_of(&text, "Q").contains(r#"draw:caption-type="straight-line""#), "{}", style_of(&text, "Q"));
    assert!(written.notes.iter().all(|n| n.class() != "object_stand_in"), "{:?}", written.notes);
    let (back, report) = read_again(&written, "Q", "callout");
    assert_eq!(report.not_kept("element_kind"), 0, "opening the copy names no element kind: {:?}", report.warnings);
    same_shape(&o.doc, &back, "Q", "callout");
}

#[test]
fn v137_a_flip_of_a_callout_mirrors_its_point_and_rides_in_data() {
    let o = drawing_of(CAPTION_STYLE, CAPTION);
    for (axis, x, y, flipped) in [("FlipX", "2.5in", "2in", (1.0, 0.0)), ("FlipY", "-0.5in", "-1in", (0.0, 1.0))] {
        let mut doc = o.doc.clone();
        put(&mut doc, id_of(&o, "Q"), axis, 1.0);
        let written = copy(&doc, axis);
        let text = content(&written.bytes);
        let q = element(&text, "Q");
        assert!(q.starts_with("<draw:caption "), "{axis}: {q}");
        let attrs = attrs_of(start_tag(&q));
        assert_eq!(attrs.get("draw:caption-point-x").map(String::as_str), Some(x), "{axis}: {q}");
        assert_eq!(attrs.get("draw:caption-point-y").map(String::as_str), Some(y), "{axis}: {q}");
        assert_eq!(attrs.get("draw:transform"), None, "{axis}: {q}");
        assert!(style_of(&text, "Q").contains(axis), "{axis}: the flip is in tier 2: {}", style_of(&text, "Q"));
        let (back, _) = read_again(&written, "Q", axis);
        assert_eq!(flips(shape_named(&back, "Q")), flipped, "{axis}");
        same_shape(&doc, &back, "Q", axis);
    }
}

// ---- V138: a dimension line ---------------------------------------------------------------------------------------------------------------------------------

fn points_of(content: &str) -> [String; 4] {
    let e = element(content, "M");
    ["svg:x1", "svg:y1", "svg:x2", "svg:y2"].map(|name| attr(start_tag(&e), name).unwrap())
}

#[test]
fn v138_a_copy_of_a_dimension_line_is_a_measure_and_one_flip_by_cell_swaps_its_points() {
    let o = drawing_of(MEASURE_STYLE, MEASURE);
    // No edit of the cells (`shape.flip` vertical moves no end of a level line and sets no cell): the points in the file's order.
    let written = copy(&o.doc, "measure");
    let text = content(&written.bytes);
    let m = element(&text, "M");
    assert!(m.starts_with("<draw:measure "), "a draw:line in its place fails: {m}");
    assert_eq!(points_of(&text), ["1in", "3in", "3in", "3in"].map(str::to_owned));
    assert_eq!(attr(start_tag(&m), "draw:transform"), None, "{m}");
    assert!(style_of(&text, "M").contains(r#"draw:measure-align="automatic""#), "{}", style_of(&text, "M"));
    assert!(written.notes.iter().all(|n| n.class() != "object_stand_in"), "{:?}", written.notes);
    let (back, report) = read_again(&written, "M", "measure");
    assert_eq!(report.not_kept("element_kind"), 0, "{:?}", report.warnings);
    same_shape(&o.doc, &back, "M", "measure");

    // `FlipY` 1 by cell: the points in the other order, the dimension below them in LibreOffice.
    let mut doc = o.doc.clone();
    put(&mut doc, id_of(&o, "M"), "FlipY", 1.0);
    let written = copy(&doc, "measure flipped");
    let text = content(&written.bytes);
    let m = element(&text, "M");
    assert!(m.starts_with("<draw:measure "), "{m}");
    assert_eq!(points_of(&text), ["3in", "3in", "1in", "3in"].map(str::to_owned));
    assert_eq!(attr(start_tag(&m), "draw:transform"), None, "{m}");
    assert!(style_of(&text, "M").contains(r#"draw:measure-align="automatic""#), "{}", style_of(&text, "M"));
    let (back, _) = read_again(&written, "M", "measure flipped");
    assert_eq!(flips(shape_named(&back, "M")), (0.0, 1.0));
    same_shape(&doc, &back, "M", "measure flipped");
}

// ---- V139: a 3-D scene --------------------------------------------------------------------------------------------------------------------------------------

#[test]
fn v139_a_copy_of_a_scene_is_a_scene_with_its_lights_solids_and_the_solids_style_once() {
    let o = drawing_of(SCENE_STYLES, &scene());
    let written = copy(&o.doc, "scene");
    let text = content(&written.bytes);
    let was = element(&content(&o.bytes), "S");
    let s = element(&text, "S");
    assert!(s.starts_with("<dr3d:scene "), "a draw:custom-shape in its place fails: {s}");
    let (mut now, mut before) = (attrs_of(start_tag(&s)), attrs_of(start_tag(&was)));
    for gone in ["draw:style-name", "draw:z-index", "xmlns:dr3d"] {
        now.remove(gone);
        before.remove(gone);
    }
    assert_eq!(now, before, "every attribute as read");
    assert_eq!(inside(&s), inside(&was), "the light and the solid whole, in order");
    assert!(!s.contains("<text:p"), "a scene holds no text: {s}");
    let (all, solid_style) = (text.matches(r#"style:name="gr2""#).count(), style(&text, "gr2"));
    assert_eq!(all, 1, "gr2 is written once: {text}");
    assert!(solid_style.contains(r##"draw:fill-color="#cc0000""##) && solid_style.contains(r#"dr3d:edge-rounding="20%""#), "{solid_style}");
    assert!(inside(&s).contains(r#"draw:style-name="gr2""#), "{s}");
    assert!(written.notes.iter().all(|n| n.class() != "object_stand_in"), "{:?}", written.notes);
    let (back, report) = read_again(&written, "S", "scene");
    assert_eq!(report.not_kept("element_kind"), 0, "{:?}", report.warnings);
    same_shape(&o.doc, &back, "S", "scene");

    let mut doc = o.doc.clone();
    put(&mut doc, id_of(&o, "S"), "FlipX", 1.0);
    let written = copy(&doc, "scene flipped");
    let text = content(&written.bytes);
    let s = element(&text, "S");
    assert_eq!(attr(start_tag(&s), "dr3d:transform").as_deref(), Some("rotatex (0.3) scale (-1 1 1)"), "{s}");
    assert!(style_of(&text, "S").contains("FlipX"), "the flip is in tier 2: {}", style_of(&text, "S"));
    assert_eq!(text.matches(r#"style:name="gr2""#).count(), 1, "{text}");
    let (back, _) = read_again(&written, "S", "scene flipped");
    assert_eq!(flips(shape_named(&back, "S")), (1.0, 0.0));
}

// ---- V142: a text box beside an image map -----------------------------------------------------------------------------------------------------------------

#[test]
fn v142_a_copy_of_a_flipped_text_box_beside_an_image_map_or_a_contour_is_an_unflipped_frame_with_the_flip_in_data() {
    for (what, more, element_name) in [("map", MAP, "<draw:image-map>"), ("contour", CONTOUR, "<draw:contour-polygon ")] {
        let o = drawing_of(crate::write::plan::write_splice_flip::GR, &text_box(more));
        assert_eq!(connected(&o.doc), [("F".to_owned(), 3)], "{what}");
        let mut doc = o.doc.clone();
        put(&mut doc, id_of(&o, "F"), "FlipX", 1.0);
        let written = copy(&doc, &format!("text box {what}"));
        let text = content(&written.bytes);
        let f = element(&text, "F");
        assert!(f.starts_with("<draw:frame "), "{what}: a draw:custom-shape in its place fails: {f}");
        assert_eq!(attr(start_tag(&f), "draw:transform"), None, "{what}: unflipped: {f}");
        let body = inside(&f);
        let (text_box_at, kept_at) = (body.find("<draw:text-box>").expect("a text box"), body.find(element_name).expect("the kept element"));
        assert!(text_box_at < kept_at && body.contains("<text:p>T</text:p>"), "{what}: {f}");
        assert!(style_of(&text, "F").contains("FlipX"), "{what}: the flip is in tier 2: {}", style_of(&text, "F"));
        // The glue id is that of LibreOffice's left middle point, a flip across having put the row on the left.
        assert_eq!(attr(start_tag(&element(&text, "C")), "draw:end-glue-point").as_deref(), Some("3"), "{what}: {text}");
        let (back, _) = read_again(&written, "F", &format!("text box {what}"));
        assert_eq!(flips(shape_named(&back, "F")), (1.0, 0.0), "{what}");
        assert_eq!(connected(&back), [("F".to_owned(), 3)], "{what}");
        same_shape(&doc, &back, "F", what);
    }
}

// ---- V143: the stand-ins and their note ---------------------------------------------------------------------------------------------------------------------

fn object_stand_ins(written: &Written) -> Vec<String> {
    written.notes.iter().filter(|n| n.class() == "object_stand_in").map(ToString::to_string).collect()
}

/// A model text `NEW` given to the shape `id`.
fn with_text(doc: &mut Document, id: u32, words: &str) {
    shape_mut(doc, 0, id).text = Some(Arc::new(Text { parts: vec![TextPart::Chars(Arc::from(words))], ..Default::default() }));
}

#[test]
fn v143_a_callout_given_a_text_is_a_stand_in_that_keeps_the_words_and_the_point_and_says_so() {
    let o = drawing_of(CAPTION_STYLE, CAPTION);
    let mut doc = o.doc.clone();
    with_text(&mut doc, id_of(&o, "Q"), "NEW");
    let written = copy(&doc, "callout with a text");
    let text = content(&written.bytes);
    let q = element(&text, "Q");
    assert!(q.starts_with("<draw:custom-shape "), "{q}");
    assert!(q.contains("NEW") && !q.contains("CAP"), "the new words alone: {q}");
    assert!(!text.contains("<draw:caption"), "a draw:caption holding NEW fails: {text}");
    assert!(style_of(&text, "Q").contains("diacraft:markup"), "the caption's points are in diacraft:markup: {}", style_of(&text, "Q"));
    let notes = object_stand_ins(&written);
    assert_eq!(notes.len(), 1, "{:?}", written.notes);
    assert!(notes[0].contains("plain shape"), "LibreOffice draws a plain shape in its place: {}", notes[0]);
    assert!(written.notes.iter().any(|n| *n == diacraft_odg::SaveNote::ObjectStandIn { page: 0, shape: id_of(&o, "Q") }), "{:?}", written.notes);
    let (back, _) = read_again(&written, "Q", "callout with a text");
    let read = shape_named(&back, "Q");
    let words: String =
        read.text.iter().flat_map(|t| t.parts.iter()).filter_map(|p| if let TextPart::Chars(c) = p { Some(c.to_string()) } else { None }).collect();
    assert!(words.contains("NEW") && !words.contains("CAP"), "{words:?}");
    let kept = read.ext.get().map(|d| d.odf.kept.raw.get("draw:caption-point-x").map(str::to_owned)).unwrap_or_default();
    assert_eq!(kept.as_deref(), Some("-0.5in"), "the caption's markup is kept");
}

#[test]
fn v143_a_form_control_is_always_a_stand_in_with_the_note() {
    let o = drawing_of(crate::write::plan::write_splice_flip::GR, CONTROL);
    let written = copy(&o.doc, "control");
    let q = element(&content(&written.bytes), "Q");
    assert!(q.starts_with("<draw:custom-shape "), "{q}");
    assert_eq!(object_stand_ins(&written).len(), 1, "{:?}", written.notes);
    let (_, report) = read_again(&written, "Q", "control");
    assert_eq!(report.not_kept("element_kind"), 0, "the copy is a custom shape: {:?}", report.warnings);
}

#[test]
fn v143_a_scene_given_an_outline_is_a_stand_in_and_says_so() {
    let o = drawing_of(SCENE_STYLES, &scene());
    let mut doc = o.doc.clone();
    with_rows(&mut doc, id_of(&o, "S"), vec![row("MoveTo", 1, &[("X", 0.0), ("Y", 0.0)], None), row("LineTo", 2, &[("X", 1.0), ("Y", 1.0)], None)]);
    let written = copy(&doc, "scene with an outline");
    let text = content(&written.bytes);
    let s = element(&text, "S");
    assert!(s.starts_with("<draw:custom-shape "), "{s}");
    assert!(!text.contains("<dr3d:scene"), "{text}");
    assert_eq!(object_stand_ins(&written).len(), 1, "{:?}", written.notes);
}

#[test]
fn v143_a_scene_given_a_text_is_a_stand_in_and_never_a_scene_holding_a_text_p() {
    let o = drawing_of(SCENE_STYLES, &scene());
    let mut doc = o.doc.clone();
    with_text(&mut doc, id_of(&o, "S"), "NEW");
    let written = copy(&doc, "scene with a text");
    let text = content(&written.bytes);
    assert!(element(&text, "S").starts_with("<draw:custom-shape "), "{text}");
    assert!(!text.contains("<dr3d:scene"), "a dr3d:scene holding the text NEW fails: {text}");
    assert_eq!(object_stand_ins(&written).len(), 1, "{:?}", written.notes);
}

#[test]
fn v143_an_object_that_is_no_stand_in_says_nothing() {
    let o = drawing_of(crate::write::plan::write_splice_flip::GR, PLAIN_TRIANGLE);
    assert!(object_stand_ins(&copy(&o.doc, "a plain custom shape")).is_empty());
}

// ---- V144: a new shape in a save into the file -------------------------------------------------------------------------------------------------------------

/// A copy of the shape `name` as the engine's duplicate makes it: a new `ID`, a new name, a step to the right, and no `xml:id` or `draw:id` (a copy would be a second element with the same).
fn duplicated(o: &Open, name: &str, copy_name: &str) -> Document {
    let mut doc = o.doc.clone();
    let page = doc.pages.get(0).expect("a page");
    let next = page.shapes.iter().map(|s| s.id).max().unwrap_or(0) + 1;
    let mut shape = shape_named(&o.doc, name).clone();
    shape.id = next;
    shape.name_u = Some(Arc::from(copy_name));
    shape.name = Some(Arc::from(copy_name));
    let x = num_of(&shape, "PinX") + 1.0;
    let sheet = Arc::make_mut(&mut shape.sheet);
    if let Some(cell) = sheet.cells.get_mut("PinX") {
        cell.value = diacraft_doc::Value::from_number(x);
    }
    if shape.ext.get().is_some() {
        let data = shape.ext.make_mut();
        let kept: Vec<(String, String)> =
            data.odf.kept.raw.iter().filter(|(k, _)| !matches!(*k, "xml:id" | "draw:id")).map(|(k, v)| (k.to_owned(), v.to_owned())).collect();
        data.odf.kept.raw = RawAttrs::from_pairs(kept);
    }
    crate::write::shapes::write_new::push_shape(&mut doc, shape);
    doc
}

#[test]
fn v144_a_duplicated_callout_is_a_second_caption_in_a_save_into_the_file() {
    let o = drawing_of(CAPTION_STYLE, CAPTION);
    let doc = duplicated(&o, "Q", "Q2");
    let written = real(&doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("refused: {e}"));
    assert!(written.edited);
    let text = content(&written.bytes);
    assert_eq!(text.matches("<draw:caption ").count(), 2, "{text}");
    let q2 = element(&text, "Q2");
    let attrs = attrs_of(start_tag(&q2));
    assert_eq!(attrs.get("draw:caption-point-x").map(String::as_str), Some("-0.5in"), "{q2}");
    assert_eq!(attrs.get("draw:caption-point-y").map(String::as_str), Some("2in"), "{q2}");
    assert_eq!(attrs.get("svg:x").map(String::as_str), Some("2in"), "the copy's frame: {q2}");
    assert!(inside(&q2).contains("<text:p>CAP</text:p>"), "{q2}");
}

#[test]
fn v144_a_duplicated_scene_is_a_second_scene_and_the_solids_style_stays_once() {
    let o = drawing_of(SCENE_STYLES, &scene());
    let doc = duplicated(&o, "S", "S2");
    let written = real(&doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("refused: {e}"));
    let text = content(&written.bytes);
    assert_eq!(text.matches("<dr3d:scene ").count(), 2, "{text}");
    assert_eq!(text.matches(r#"style:name="gr2""#).count(), 1, "gr2 is written once: {text}");
    let s2 = element(&text, "S2");
    assert!(s2.contains("<dr3d:extrude") && s2.contains("<dr3d:light"), "{s2}");
}
