//! **The flips a save into the file writes** (the bullet on flips, item 6): a caption, a dimension line, a text
//! box that holds more than its text, an element with no content flipped beside a change of its text, outlines of NURBS, splines and infinite lines, a turn of a plain element whose transform flips it, and a
//! 3-D scene. Embedded objects, tables and form controls stay refused, in new words. The vectors are.
//!
//! **What is asserted is the standard markup** and DiaCraft's reading of it. `ODGSPLICEFLIP_OUT` names a folder into which the files are written, for a look by LibreOffice (headless).

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, Row, Section, ShapeType, Text, TextPart, Value};
use diacraft_odg::WriteError;

use crate::support::drawing::Drawing;
use crate::write::plan::write_core::{Open, num_of, open, part, real, set_num, shape_mut};
use crate::write::plan::write_splice_flip::{
    GR, attr, connected, drawing, element, flips, geometry, id_of, keep_for_a_look, put, same_turn, saved, shape_named, start_tag, style,
};

const REFUSED: &str =
    "a flip of an embedded object, a table or a form control (LibreOffice cannot draw its mirror image: undo the flip, or save as .diacraft)";

// ---- V129: a caption --------------------------------------------------------------------------------------------------------------------------------------

const CAPTION: &str = r#"<draw:caption draw:style-name="gr1" draw:layer="layout" draw:name="Q" xml:id="q" draw:id="q" svg:x="1in" svg:y="2in" svg:width="2in" svg:height="1in" draw:caption-point-x="-0.5in" draw:caption-point-y="2in"><text:p>CAP</text:p></draw:caption>"#;

// ---- V130: a dimension line -------------------------------------------------------------------------------------------------------------------------------

const MEASURE: &str = r#"<draw:measure draw:style-name="gr1" draw:layer="layout" draw:name="M" svg:x1="1in" svg:y1="3in" svg:x2="3in" svg:y2="3in"><text:p/></draw:measure>"#;

// ---- V131: a text box that holds more than its text ---------------------------------------------------------------------------------------------------------

const MAP: &str = r#"<draw:image-map><draw:area-rectangle svg:x="0cm" svg:y="0cm" svg:width="1cm" svg:height="1cm" xlink:href="https://example.org/" xlink:type="simple"/></draw:image-map>"#;
const CONTOUR: &str = r#"<draw:contour-polygon svg:width="4cm" svg:height="2cm" svg:viewBox="0 0 4000 2000" draw:points="0,0 4000,0 4000,2000" draw:recreate-on-edit="false"/>"#;

// ---- V133: outlines of NURBS, splines and infinite lines -----------------------------------------------------------------------------------------------------

pub(crate) const PLAIN_TRIANGLE: &str = r#"<draw:custom-shape draw:style-name="gr1" draw:layer="layout" draw:name="N" svg:x="1in" svg:y="1in" svg:width="2in" svg:height="1in"><text:p/><draw:enhanced-geometry svg:viewBox="0 0 21600 21600" draw:type="non-primitive" draw:enhanced-path="M 0 21600 L 21600 21600 0 0 Z N"/></draw:custom-shape>"#;

// ---- V134: a turn of a plain element whose transform flips it ----------------------------------------------------------------------------------------------

const FLIPPED_RECT: &str = r#"<draw:rect draw:style-name="gr1" draw:layer="layout" draw:name="R" svg:width="2in" svg:height="1in" draw:transform="scale (1 -1) translate (1in 3in)"/>"#;
const FLIPPED_ACROSS: &str = r#"<draw:ellipse draw:style-name="gr1" draw:layer="layout" draw:name="R" svg:width="2in" svg:height="1in" draw:transform="scale (-1 1) translate (3in 2in)"/>"#;

pub(crate) fn content(bytes: &[u8]) -> String {
    part(bytes, "content.xml")
}

/// An element without the name of its style, which a save may give a copy of.
fn unstyled(element: &str) -> String {
    match attr(start_tag(element), "draw:style-name") {
        Some(name) => element.replacen(&format!(" draw:style-name=\"{name}\""), "", 1),
        None => element.to_owned(),
    }
}

/// The style the element of `name` has in `content`.
fn style_of(content: &str, name: &str) -> String {
    let e = element(content, name);
    style(content, &attr(start_tag(&e), "draw:style-name").expect("a style"))
}

/// Saves `doc` over `o`, and the file as it was written, read again, ready for a further edit.
#[track_caller]
fn again(o: &Open, doc: &Document) -> Open {
    let (written, back) = saved(o, doc);
    Open { bytes: written.bytes, doc: back.doc, index: back.index }
}

#[track_caller]
fn refused(o: &Open, doc: &Document, words: &str) {
    match real(doc, &o.bytes, &o.index) {
        Err(WriteError::Unsupported(said)) => assert_eq!(said, words),
        Err(other) => panic!("refused in other words: {other}"),
        Ok(written) => panic!("written: {}", content(&written.bytes)),
    }
}

/// Puts `to` the number of the cell `name` into the model's shape `id`, as `put` does.
pub(crate) fn with(o: &Open, id: u32, cells: &[(&str, f64)]) -> Document {
    let mut doc = o.doc.clone();
    for (name, value) in cells {
        put(&mut doc, id, name, *value);
    }
    doc
}

/// A connector from the right of the page glued to the right middle (glue id 1) of the shape `target`.
fn connector(target: &str) -> String {
    format!(
        r#"<draw:connector draw:style-name="gr1" draw:layer="layout" draw:name="C" svg:x1="12cm" svg:y1="4cm" svg:x2="7cm" svg:y2="4cm" draw:end-shape="{target}" draw:end-glue-point="1" svg:d="M 12000 4000 L 7000 4000" svg:viewBox="0 0 12001 4001"><text:p/></draw:connector>"#
    )
}

fn glue_point_of(content: &str) -> String {
    attr(start_tag(&element(content, "C")), "draw:end-glue-point").expect("a glue point")
}

fn point_of(content: &str) -> (String, String) {
    let e = element(content, "Q");
    let tag = start_tag(&e);
    (attr(tag, "draw:caption-point-x").unwrap(), attr(tag, "draw:caption-point-y").unwrap())
}

#[test]
fn v129_a_flip_of_a_caption_mirrors_its_point_in_its_frame_and_a_flip_back_after_a_reopen_restores_it() {
    let o = open(&drawing(CAPTION));
    keep_for_a_look("v129_before.odg", &o.bytes);
    let was = element(&content(&o.bytes), "Q");
    for (axis, x, y, flipped, tag) in [("FlipX", "2.5in", "2in", (1.0, 0.0), "x"), ("FlipY", "-0.5in", "-1in", (0.0, 1.0), "y")] {
        let doc = with(&o, id_of(&o, "Q"), &[(axis, 1.0)]);
        let (written, back) = saved(&o, &doc);
        keep_for_a_look(&format!("v129_{tag}.odg"), &written.bytes);
        let text = content(&written.bytes);
        assert_eq!(point_of(&text), (x.to_owned(), y.to_owned()), "{axis}");
        let now = element(&text, "Q");
        let restored = now
            .replace(&format!("draw:caption-point-x=\"{x}\""), "draw:caption-point-x=\"-0.5in\"")
            .replace(&format!("draw:caption-point-y=\"{y}\""), "draw:caption-point-y=\"2in\"");
        assert_eq!(unstyled(&restored), unstyled(&was), "{axis}: nothing else of the element changed");
        assert!(style_of(&text, "Q").contains(axis), "{axis}: the flip rides in DiaCraft's data: {}", style_of(&text, "Q"));
        assert_eq!(flips(shape_named(&back.doc, "Q")), flipped, "{axis}");

        // The file read again, flipped back and saved: the point is the file's first.
        let o2 = Open { bytes: written.bytes, doc: back.doc, index: back.index };
        let doc = with(&o2, id_of(&o2, "Q"), &[(axis, 0.0)]);
        let o3 = again(&o2, &doc);
        assert_eq!(point_of(&content(&o3.bytes)), ("-0.5in".to_owned(), "2in".to_owned()), "{axis}: back");
        assert_eq!(flips(shape_named(&o3.doc, "Q")), (0.0, 0.0), "{axis}: back");
    }
}

#[test]
fn v129_a_turn_of_a_flipped_caption_is_written_upright_with_its_angle_in_data_and_keeps_its_point() {
    let o = open(&drawing(CAPTION));
    let o2 = again(&o, &with(&o, id_of(&o, "Q"), &[("FlipX", 1.0)]));
    let doc = with(&o2, id_of(&o2, "Q"), &[("Angle", 0.5)]);
    let o3 = again(&o2, &doc);
    let text = content(&o3.bytes);
    let turned = element(&text, "Q");
    // A callout's frame is written upright about its middle, its turn riding in DiaCraft's data, so no `draw:transform` says it.
    assert_eq!(attr(start_tag(&turned), "draw:transform"), None, "{turned}");
    assert_eq!(point_of(&text), ("2.5in".to_owned(), "2in".to_owned()));
    let q = shape_named(&o3.doc, "Q");
    assert_eq!(flips(q), (1.0, 0.0));
    same_turn(num_of(q, "Angle"), 0.5, "the angle read back");
}

#[test]
fn v131_a_connector_glued_to_a_flipped_caption_is_glued_by_place() {
    let o = open(&drawing(&format!("{CAPTION}{}", connector("q"))));
    assert_eq!(connected(&o.doc), [("Q".to_owned(), 3)]);
    let o2 = again(&o, &with(&o, id_of(&o, "Q"), &[("FlipX", 1.0)]));
    assert_eq!(glue_point_of(&content(&o2.bytes)), "3", "LibreOffice's left middle");
    assert_eq!(connected(&o2.doc), [("Q".to_owned(), 3)], "the session's right middle, which the flip put on the left");
    let o3 = again(&o2, &with(&o2, id_of(&o2, "Q"), &[("FlipX", 0.0)]));
    assert_eq!(glue_point_of(&content(&o3.bytes)), "1");
    assert_eq!(connected(&o3.doc), [("Q".to_owned(), 3)]);
}

fn points_of(content: &str) -> [String; 4] {
    let e = element(content, "M");
    ["svg:x1", "svg:y1", "svg:x2", "svg:y2"].map(|name| attr(start_tag(&e), name).unwrap())
}

#[test]
fn v130_a_flip_of_a_dimension_line_writes_its_points_in_the_other_order_and_reads_back_as_the_session_has_it() {
    let o = open(&drawing(MEASURE));
    keep_for_a_look("v130_before.odg", &o.bytes);
    let session = shape_named(&o.doc, "M").clone();
    let doc = with(&o, session.id, &[("FlipY", 1.0)]);
    let (written, back) = saved(&o, &doc);
    keep_for_a_look("v130.odg", &written.bytes);
    let text = content(&written.bytes);
    assert_eq!(points_of(&text), ["3in", "3in", "1in", "3in"].map(str::to_owned));
    let read = shape_named(&back.doc, "M");
    for name in ["BeginX", "BeginY", "EndX", "EndY"] {
        assert!((num_of(read, name) - num_of(&session, name)).abs() < 1e-6, "{name}: {} against {}", num_of(read, name), num_of(&session, name));
    }
    assert_eq!(flips(read), (0.0, 1.0));

    // A move of the flipped line keeps the order, and the flip back writes the first order.
    let o2 = Open { bytes: written.bytes, doc: back.doc, index: back.index };
    let m = id_of(&o2, "M");
    let (by, ey) = (num_of(shape_named(&o2.doc, "M"), "BeginY"), num_of(shape_named(&o2.doc, "M"), "EndY"));
    let o3 = again(&o2, &with(&o2, m, &[("BeginY", by - 1.0), ("EndY", ey - 1.0), ("PinY", by - 1.0)]));
    assert_eq!(points_of(&content(&o3.bytes)), ["3in", "4in", "1in", "4in"].map(str::to_owned), "moved down an inch");
    let o4 = again(&o3, &with(&o3, id_of(&o3, "M"), &[("FlipY", 0.0)]));
    assert_eq!(points_of(&content(&o4.bytes)), ["1in", "4in", "3in", "4in"].map(str::to_owned), "flipped back");
    let read = shape_named(&o4.doc, "M");
    assert_eq!(flips(read), (0.0, 0.0));
    assert!((num_of(read, "BeginX") - num_of(&session, "BeginX")).abs() < 1e-6);
}

#[test]
fn v130_a_dimension_line_in_a_group_is_written_in_the_other_order_when_the_group_is_flipped() {
    let shapes = format!(
        r#"<draw:g draw:name="K">{MEASURE}<draw:rect draw:style-name="gr1" draw:layer="layout" draw:name="B" svg:x="1in" svg:y="4in" svg:width="2in" svg:height="1in"/></draw:g>"#
    );
    let o = open(&drawing(&shapes));
    let group = shape_named(&o.doc, "K");
    let member = |doc: &Document| shape_named(doc, "K").children.iter().find(|c| c.name_u.as_deref() == Some("M")).unwrap().as_ref().clone();
    let session = member(&o.doc);
    let doc = with(&o, group.id, &[("FlipY", 1.0)]);
    let (written, back) = saved(&o, &doc);
    keep_for_a_look("v130_group.odg", &written.bytes);
    let text = content(&written.bytes);
    // The group's flip about its middle (4 in down the page) puts the line at 5 in, written from its second point to its first.
    assert_eq!(points_of(&text), ["3in", "5in", "1in", "5in"].map(str::to_owned));
    let read = member(&back.doc);
    for name in ["BeginX", "BeginY", "EndX", "EndY", "FlipX", "FlipY"] {
        assert!((num_of(&read, name) - num_of(&session, name)).abs() < 1e-6, "{name}: {} against {}", num_of(&read, name), num_of(&session, name));
    }
    let o2 = Open { bytes: written.bytes, doc: back.doc, index: back.index };
    let o3 = again(&o2, &with(&o2, id_of(&o2, "K"), &[("FlipY", 0.0)]));
    assert_eq!(points_of(&content(&o3.bytes)), ["1in", "3in", "3in", "3in"].map(str::to_owned), "flipped back");
}

fn kept_frame(more: &str) -> String {
    format!(
        r#"<draw:frame draw:style-name="gr1" draw:layer="layout" draw:name="F" xml:id="f" draw:id="f" svg:x="3cm" svg:y="3cm" svg:width="4cm" svg:height="2cm"><draw:text-box><text:p>T</text:p></draw:text-box>{more}</draw:frame>{}"#,
        connector("f")
    )
}

#[test]
fn v131_a_flip_of_a_text_box_beside_an_image_map_or_a_contour_keeps_the_element_and_glues_by_place() {
    for (what, more) in [("map", MAP), ("contour", CONTOUR)] {
        let o = open(&drawing(&kept_frame(more)));
        keep_for_a_look(&format!("v131_{what}_before.odg"), &o.bytes);
        let was = element(&content(&o.bytes), "F");
        assert_eq!(connected(&o.doc), [("F".to_owned(), 3)], "{what}");
        let doc = with(&o, id_of(&o, "F"), &[("FlipX", 1.0)]);
        let (written, back) = saved(&o, &doc);
        keep_for_a_look(&format!("v131_{what}.odg"), &written.bytes);
        let text = content(&written.bytes);
        assert_eq!(unstyled(&element(&text, "F")), unstyled(&was), "{what}: the element is as it was");
        assert!(style_of(&text, "F").contains("FlipX"), "{what}: {}", style_of(&text, "F"));
        assert_eq!(glue_point_of(&text), "3", "{what}");
        assert_eq!(flips(shape_named(&back.doc, "F")), (1.0, 0.0), "{what}");
        assert_eq!(connected(&back.doc), [("F".to_owned(), 3)], "{what}");

        let o2 = Open { bytes: written.bytes, doc: back.doc, index: back.index };
        let o3 = again(&o2, &with(&o2, id_of(&o2, "F"), &[("FlipY", 1.0)]));
        assert_eq!(glue_point_of(&content(&o3.bytes)), "3", "{what}: both flips, the right middle is on the left still");
        let o4 = again(&o3, &with(&o3, id_of(&o3, "F"), &[("FlipX", 0.0)]));
        assert_eq!(glue_point_of(&content(&o4.bytes)), "1", "{what}: a vertical flip leaves the right middle on the right");
        assert_eq!(flips(shape_named(&o4.doc, "F")), (0.0, 1.0), "{what}");
        assert_eq!(connected(&o4.doc), [("F".to_owned(), 3)], "{what}");
    }
}

// ---- V132: a flip beside a change of the text or the alt text of an element with no content -----------------------------------------------------------------

#[test]
fn v132_a_flip_and_a_text_given_to_an_element_with_no_content_are_written_in_one_save() {
    for (name, shape) in [
        ("R", r#"<draw:rect draw:style-name="gr1" draw:layer="layout" draw:name="R" svg:x="1cm" svg:y="1cm" svg:width="4cm" svg:height="2cm"/>"#),
        (
            "P",
            r#"<draw:polygon draw:style-name="gr1" draw:layer="layout" draw:name="P" svg:x="1cm" svg:y="5cm" svg:width="4cm" svg:height="2cm" svg:viewBox="0 0 4000 2000" draw:points="0,2000 4000,2000 1000,0"/>"#,
        ),
        ("E", r#"<draw:ellipse draw:style-name="gr1" draw:layer="layout" draw:name="E" svg:x="1cm" svg:y="9cm" svg:width="4cm" svg:height="2cm"/>"#),
    ] {
        let o = open(&drawing(shape));
        let id = id_of(&o, name);
        let mut doc = with(&o, id, &[("FlipX", 1.0)]);
        shape_mut(&mut doc, 0, id).text = Some(Arc::new(Text { parts: vec![TextPart::Chars(Arc::from("NEW"))], ..Default::default() }));
        let (written, back) = saved(&o, &doc);
        keep_for_a_look(&format!("v132_{name}.odg"), &written.bytes);
        let after = element(&content(&written.bytes), name);
        assert!(after.starts_with("<draw:custom-shape "), "{name}: {after}");
        let (text_at, geometry_at) = (after.find("NEW").expect("the text"), after.find("<draw:enhanced-geometry").expect("a geometry"));
        assert!(text_at < geometry_at && after.contains("<text:p"), "{name}: {after}");
        assert_eq!(attr(geometry(&after), "draw:mirror-horizontal").as_deref(), Some("true"), "{name}: {after}");
        let read = shape_named(&back.doc, name);
        assert_eq!(flips(read), (1.0, 0.0), "{name}");
        let parts = read.text.as_ref().expect("a text").parts.clone();
        assert!(parts.iter().any(|p| matches!(p, TextPart::Chars(c) if c.contains("NEW"))), "{name}: {parts:?}");
    }
}

pub(crate) fn row(kind: &str, ix: u32, cells: &[(&str, f64)], formula: Option<(&str, &str)>) -> Arc<Row> {
    let mut r = Row { row_type: Some(Arc::from(kind)), ix: Some(ix), ..Row::default() };
    for (name, value) in cells {
        r.cells.insert(CellName::new(name), Cell::constant(Value::from_number(*value).unwrap()));
    }
    if let Some((name, text)) = formula {
        r.cells.insert(CellName::new(name), Cell::with_formula(text, Some(Value::from_text(text))));
    }
    Arc::new(r)
}

/// The shape's geometry replaced by one section of `rows`.
pub(crate) fn with_rows(doc: &mut Document, id: u32, rows: Vec<Arc<Row>>) {
    let shape = shape_mut(doc, 0, id);
    let sheet = Arc::make_mut(&mut shape.sheet);
    sheet.sections.retain(|s| s.name.as_str() != "Geometry");
    let mut section = Section::new("Geometry", Some(0));
    for r in rows {
        section.rows.push(r);
    }
    sheet.sections.push(Arc::new(section));
}

pub(crate) fn path_of(content: &str, name: &str) -> String {
    attr(geometry(&element(content, name)), "draw:enhanced-path").expect("a path")
}

/// The points of the cubic pieces of a path (view coordinates in), as inches of a frame 2 by 1 in with y up.
pub(crate) fn cubic_points(path: &str) -> Vec<(f64, f64)> {
    let tokens: Vec<&str> = path.split_whitespace().collect();
    let at = |x: f64, y: f64| (x * 2.0 / 21600.0, 1.0 - y / 21600.0);
    let (mut out, mut pen, mut command, mut i) = (Vec::new(), (0.0, 0.0), "", 0usize);
    while i < tokens.len() {
        if tokens[i].parse::<f64>().is_err() {
            command = tokens[i];
            i += 1;
            continue;
        }
        let n = |k: usize| tokens[i + k].parse::<f64>().unwrap();
        match command {
            "M" | "L" => {
                pen = at(n(0), n(1));
                out.push(pen);
                i += 2;
            }
            "C" => {
                let (c1, c2, to) = (at(n(0), n(1)), at(n(2), n(3)), at(n(4), n(5)));
                for k in 1..=2000 {
                    let t = f64::from(k) / 2000.0;
                    let u = 1.0 - t;
                    let blend = |a: f64, b: f64, c: f64, d: f64| u * u * u * a + 3.0 * u * u * t * b + 3.0 * u * t * t * c + t * t * t * d;
                    out.push((blend(pen.0, c1.0, c2.0, to.0), blend(pen.1, c1.1, c2.1, to.1)));
                }
                pen = to;
                i += 6;
            }
            other => panic!("a command {other} in {path}"),
        }
    }
    out
}

fn nurbs_row(last_weight_of_the_second: f64) -> Vec<Arc<Row>> {
    let e = format!("NURBS(1,3,0,0,0.25,1,0,1,0.75,1,0,{last_weight_of_the_second})");
    vec![
        row("MoveTo", 1, &[("X", 0.0), ("Y", 0.0)], None),
        row("NURBSTo", 2, &[("X", 2.0), ("Y", 0.0), ("A", 0.0), ("B", 1.0), ("C", 0.0), ("D", 1.0)], Some(("E", &e))),
    ]
}

#[test]
fn v133_a_flip_of_a_custom_shape_whose_outline_is_a_nurbs_writes_it_as_bezier_pieces() {
    let o = open(&drawing(PLAIN_TRIANGLE));
    let id = id_of(&o, "N");
    let mut doc = with(&o, id, &[("FlipY", 1.0)]);
    with_rows(&mut doc, id, nurbs_row(1.0));
    let (written, back) = saved(&o, &doc);
    keep_for_a_look("v133.odg", &written.bytes);
    let text = content(&written.bytes);
    let path = path_of(&text, "N");
    assert!(path.contains("C 5400 0 16200 0 21600 21600"), "the cubic of the spline, exactly: {path}");
    assert_eq!(attr(geometry(&element(&text, "N")), "draw:mirror-vertical").as_deref(), Some("true"));
    crate::write::plan::write_splice_flip::same_outline(shape_named(&doc, "N"), shape_named(&back.doc, "N"), "the rows come back");

    // A weight of 2 is no polynomial: Béziers fitted within 1E-4 of the diagonal.
    let mut doc = with(&o, id, &[("FlipY", 1.0)]);
    with_rows(&mut doc, id, nurbs_row(2.0));
    let (written, back) = saved(&o, &doc);
    keep_for_a_look("v133_rational.odg", &written.bytes);
    let drawn = cubic_points(path_of(&content(&written.bytes), "N").split(" N").next().unwrap().trim_end_matches(" Z"));
    let control = [(0.0, 0.0, 1.0), (0.5, 1.0, 1.0), (1.5, 1.0, 2.0), (2.0, 0.0, 1.0)];
    for k in 0..=200 {
        let t = f64::from(k) / 200.0;
        let u = 1.0 - t;
        let basis = [u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t];
        let (mut x, mut y, mut w) = (0.0, 0.0, 0.0);
        for (b, (px, py, pw)) in basis.iter().zip(control) {
            x += b * pw * px;
            y += b * pw * py;
            w += b * pw;
        }
        let off = drawn.iter().map(|p| (p.0 - x / w).hypot(p.1 - y / w)).fold(f64::MAX, f64::min);
        assert!(off < 1e-4 * 5f64.sqrt() + 1e-3, "at {t}: {off} in from the curve");
    }
    crate::write::plan::write_splice_flip::same_outline(shape_named(&doc, "N"), shape_named(&back.doc, "N"), "the rows come back");
}

#[test]
fn v133_a_spline_a_turned_elliptical_arc_and_an_infinite_line_are_written_by_the_table_of_rows() {
    let o = open(&drawing(PLAIN_TRIANGLE));
    let id = id_of(&o, "N");
    let spline = vec![
        row("MoveTo", 1, &[("X", 0.0), ("Y", 0.0)], None),
        row("SplineStart", 2, &[("X", 0.5), ("Y", 1.0), ("A", 0.0), ("B", 0.0), ("C", 1.0), ("D", 2.0)], None),
        row("SplineKnot", 3, &[("X", 1.5), ("Y", 1.0), ("A", 0.0)], None),
        row("SplineKnot", 4, &[("X", 2.0), ("Y", 0.0), ("A", 0.5)], None),
    ];
    let turned = vec![
        row("MoveTo", 1, &[("X", 0.0), ("Y", 0.0)], None),
        row("EllipticalArcTo", 2, &[("X", 2.0), ("Y", 0.0), ("A", 1.0), ("B", 0.8), ("C", 0.4), ("D", 2.0)], None),
    ];
    let endless = vec![row("InfiniteLine", 1, &[("X", 0.0), ("Y", 0.5), ("A", 1.0), ("B", 0.5)], None)];
    for (what, rows, wanted) in [("spline", spline, " Q "), ("turned arc", turned, " C "), ("infinite line", endless, " F")] {
        let mut doc = with(&o, id, &[("FlipX", 1.0)]);
        with_rows(&mut doc, id, rows);
        let (written, back) = saved(&o, &doc);
        keep_for_a_look(&format!("v133_{}.odg", what.replace(' ', "_")), &written.bytes);
        let path = path_of(&content(&written.bytes), "N");
        assert!(path.contains(wanted), "{what}: {path}");
        crate::write::plan::write_splice_flip::same_outline(shape_named(&doc, "N"), shape_named(&back.doc, "N"), what);
    }
}

#[test]
fn v134_a_turn_or_a_resize_of_a_plain_element_whose_transform_flips_it_writes_the_frame_flipped() {
    for (what, shape) in [("scale (1 -1)", FLIPPED_RECT), ("scale (-1 1)", FLIPPED_ACROSS)] {
        let o = open(&drawing(shape));
        let before = shape_named(&o.doc, "R").clone();
        assert_eq!(flips(&before), (0.0, 1.0), "{what}: the file reads");
        let angle = num_of(&before, "Angle") + std::f64::consts::FRAC_PI_6;
        for (edit, cells) in [("turned", vec![("Angle", angle)]), ("resized", vec![("Width", 3.0), ("LocPinX", 1.5)])] {
            let mut doc = o.doc.clone();
            for (name, value) in cells {
                // (A cell's formula stays, as a resize leaves the pin's.)
                if before.sheet.cell(name).is_some() {
                    set_num(shape_mut(&mut doc, 0, before.id), name, value);
                } else {
                    put(&mut doc, before.id, name, value);
                }
            }
            let (written, back) = saved(&o, &doc);
            if edit == "turned" && what == "scale (1 -1)" {
                keep_for_a_look("v134.odg", &written.bytes);
            }
            let after = element(&content(&written.bytes), "R");
            let transform = attr(start_tag(&after), "draw:transform").expect("a transform");
            assert!(transform.starts_with("scale (1 -1) rotate ("), "{what} {edit}: {transform}");
            let (session, read) = (shape_named(&doc, "R"), shape_named(&back.doc, "R"));
            assert_eq!(flips(read), (0.0, 1.0), "{what} {edit}");
            same_turn(num_of(read, "Angle"), num_of(session, "Angle"), "the angle");
            for name in ["PinX", "PinY", "Width", "Height"] {
                assert!(
                    (num_of(read, name) - num_of(session, name)).abs() < 1e-3,
                    "{what} {edit}: {name} {} against {}",
                    num_of(read, name),
                    num_of(session, name)
                );
            }
        }
    }
}

// ---- V135: what stays refused -------------------------------------------------------------------------------------------------------------------------------

#[test]
fn v135_a_flip_of_an_embedded_object_a_table_or_a_form_control_is_refused_in_words() {
    let object = r#"<draw:frame draw:style-name="gr1" draw:layer="layout" draw:name="O" svg:x="1cm" svg:y="1cm" svg:width="3cm" svg:height="2cm"><draw:object xlink:href="./Object 1" xlink:type="simple" xlink:show="embed" xlink:actuate="onLoad"/></draw:frame>"#;
    let table = r#"<draw:frame draw:style-name="gr1" draw:layer="layout" draw:name="O" svg:x="1cm" svg:y="1cm" svg:width="3cm" svg:height="2cm"><table:table><table:table-column/><table:table-row><table:table-cell><text:p>a</text:p></table:table-cell></table:table-row></table:table></draw:frame>"#;
    let control = r#"<draw:control draw:style-name="gr1" draw:layer="layout" draw:name="O" draw:control="control1" svg:x="1cm" svg:y="1cm" svg:width="3cm" svg:height="1cm"/>"#;
    for shape in [object, table, control] {
        let o = open(&drawing(shape));
        for axis in ["FlipX", "FlipY"] {
            refused(&o, &with(&o, id_of(&o, "O"), &[(axis, 1.0)]), REFUSED);
        }
        let same = real(&o.doc, &o.bytes, &o.index).expect("the undo");
        assert!(!same.edited && same.bytes == o.bytes, "the undo saves as no edit");
    }
}

// ---- V136: a 3-D scene ----------------------------------------------------------------------------------------------------------------------------------------

fn scene(more: &str) -> String {
    format!(
        r##"<dr3d:scene draw:style-name="gr1" draw:layer="layout" draw:name="S" svg:x="1in" svg:y="2in" svg:width="2.5in" svg:height="2.5in" dr3d:projection="parallel" dr3d:shade-mode="flat"{more}><dr3d:light dr3d:diffuse-color="#ffffff" dr3d:direction="(0 0 1)" dr3d:enabled="true"/><dr3d:extrude draw:style-name="gr1" svg:viewBox="0 0 3000 2000" svg:d="M0 0 L0 2000 3000 2000 Z"/></dr3d:scene>"##
    )
}

fn scene_transform(content: &str) -> Option<String> {
    attr(start_tag(&element(content, "S")), "dr3d:transform")
}

#[test]
fn v136_a_flip_of_a_3d_scene_writes_its_mirror_last_in_its_transform_and_a_flip_back_restores_it() {
    let o = open(&Drawing::a4().auto(GR).page(&scene(r#" dr3d:transform="rotatex (0.3)""#)));
    keep_for_a_look("v136_before.odg", &o.bytes);
    let was = element(&content(&o.bytes), "S");
    for (axis, term, flipped) in [("FlipX", "scale (-1 1 1)", (1.0, 0.0)), ("FlipY", "scale (1 -1 1)", (0.0, 1.0))] {
        let (written, back) = saved(&o, &with(&o, id_of(&o, "S"), &[(axis, 1.0)]));
        if axis == "FlipX" {
            keep_for_a_look("v136.odg", &written.bytes);
        }
        let text = content(&written.bytes);
        assert_eq!(scene_transform(&text).as_deref(), Some(format!("rotatex (0.3) {term}").as_str()), "{axis}");
        let restored = element(&text, "S").replace(&format!(" {term}\""), "\"");
        assert_eq!(unstyled(&restored), unstyled(&was), "{axis}: nothing else of the scene changed");
        assert!(style_of(&text, "S").contains(axis), "{axis}: {}", style_of(&text, "S"));
        assert_eq!(flips(shape_named(&back.doc, "S")), flipped, "{axis}");
        let o2 = Open { bytes: written.bytes, doc: back.doc, index: back.index };
        let o3 = again(&o2, &with(&o2, id_of(&o2, "S"), &[(axis, 0.0)]));
        assert_eq!(scene_transform(&content(&o3.bytes)).as_deref(), Some("rotatex (0.3)"), "{axis}: back");
        assert_eq!(flips(shape_named(&o3.doc, "S")), (0.0, 0.0), "{axis}: back");
    }
    // Both flips at once, and back.
    let o2 = again(&o, &with(&o, id_of(&o, "S"), &[("FlipX", 1.0), ("FlipY", 1.0)]));
    assert_eq!(scene_transform(&content(&o2.bytes)).as_deref(), Some("rotatex (0.3) scale (-1 1 1) scale (1 -1 1)"));
    let o3 = again(&o2, &with(&o2, id_of(&o2, "S"), &[("FlipX", 0.0), ("FlipY", 0.0)]));
    assert_eq!(scene_transform(&content(&o3.bytes)).as_deref(), Some("rotatex (0.3)"));
}

#[test]
fn v136_a_scene_with_no_transform_or_another_camera_takes_the_term_or_a_matrix() {
    let o = open(&Drawing::a4().auto(GR).page(&scene("")));
    let o2 = again(&o, &with(&o, id_of(&o, "S"), &[("FlipX", 1.0)]));
    assert_eq!(scene_transform(&content(&o2.bytes)).as_deref(), Some("scale (-1 1 1)"));
    let o3 = again(&o2, &with(&o2, id_of(&o2, "S"), &[("FlipX", 0.0)]));
    assert_eq!(scene_transform(&content(&o3.bytes)), None, "the attribute the flip added goes");

    // A parallel scene is projected along z whatever its camera says, so its mirror is the scale; a perspective one's plane holds its line of sight.
    let o = open(&Drawing::a4().auto(GR).page(&scene(r#" dr3d:vpn="(0 0 1)" dr3d:vup="(1 0 0)""#)));
    let o2 = again(&o, &with(&o, id_of(&o, "S"), &[("FlipX", 1.0)]));
    assert_eq!(scene_transform(&content(&o2.bytes)).as_deref(), Some("scale (-1 1 1)"));
    let o3 = again(&o2, &with(&o2, id_of(&o2, "S"), &[("FlipX", 0.0)]));
    assert_eq!(scene_transform(&content(&o3.bytes)), None);

    let sideways = scene(r#" dr3d:vpn="(0 0 1)" dr3d:vup="(1 0 0)""#).replace(r#"dr3d:projection="parallel""#, r#"dr3d:projection="perspective""#);
    let o = open(&Drawing::a4().auto(GR).page(&sideways));
    let o2 = again(&o, &with(&o, id_of(&o, "S"), &[("FlipX", 1.0)]));
    assert_eq!(scene_transform(&content(&o2.bytes)).as_deref(), Some("matrix (1 0 0 0 -1 0 0 0 1 0 0 0)"));
    let o3 = again(&o2, &with(&o2, id_of(&o2, "S"), &[("FlipX", 0.0)]));
    assert_eq!(scene_transform(&content(&o3.bytes)), None);
}

// ---- a shape in a hyperlink (`draw:a`): the flip is the shape's, and the hyperlink stays round it ------------------------------------------------------------

#[test]
fn a_shape_in_a_hyperlink_is_flipped_as_any_other_and_stays_in_it() {
    let o = open(&drawing(
        r#"<draw:a xlink:href="https://example.org/" xlink:type="simple"><draw:rect draw:style-name="gr1" draw:layer="layout" draw:name="L" svg:x="5cm" svg:y="1cm" svg:width="2cm" svg:height="1cm"/></draw:a>"#,
    ));
    let modelled: Vec<_> = o.doc.pages.get(0).unwrap().shapes.iter().map(|s| (s.name_u.as_deref(), s.kind.clone())).collect();
    assert_eq!(modelled, [(Some("L"), ShapeType::Shape)], "the hyperlink is no shape, and no group");
    let o2 = again(&o, &with(&o, id_of(&o, "L"), &[("FlipX", 1.0)]));
    let flipped = content(&o2.bytes);
    assert!(flipped.contains(r#"<draw:a xlink:href="https://example.org/" xlink:type="simple"><draw:custom-shape "#), "{flipped}");
    assert!(flipped.contains("</draw:custom-shape></draw:a></draw:page>"), "{flipped}");
    let shape = o2.doc.pages.get(0).and_then(|p| p.shapes.get(0)).expect("the shape is there again");
    assert_eq!(num_of(shape, "FlipX"), 1.0);
}
