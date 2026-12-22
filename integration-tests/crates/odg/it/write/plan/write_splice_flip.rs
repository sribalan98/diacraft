//! **A save into the file writes a flip of any shape of the file** (the bullet on flips, items 1 to 5). A flip of a shape's frame is written,
//! not refused as "a flip, a scale or a shear of a shape's frame". The vectors are.
//!
//! **What is asserted is the standard markup** (element name, mirrors, transform, `style:mirror`, glue ids, the path) and DiaCraft's reading of it. `ODGSPLICEFLIP_OUT` names a folder into which the files are
//! written, for a look by LibreOffice (headless).

use std::f64::consts::{FRAC_PI_6, PI};

use diacraft_doc::{Cell, CellName, Document, Shape, Value};
use diacraft_odg::{Written, read};

use crate::support::drawing::Drawing;
use crate::write::plan::write_core::{Open, num_of, open, open_bytes, part, real, shape_mut};

/// An automatic graphic style that says nothing of `draw:auto-grow-height`, so that a frame fitted to its text is seen (the engine tests' `GR1` hides it).
pub(crate) const GR: &str = r##"<style:style style:name="gr1" style:family="graphic"><style:graphic-properties draw:fill="solid" draw:fill-color="#3465a4" draw:stroke="solid" svg:stroke-color="#000000" svg:stroke-width="0.05cm"/></style:style>"##;

// ---- V120: a custom shape, in place -----------------------------------------------------------------------------------------------------------------------

/// A right triangle (right angle at its lower left) turned 30 degrees, no mirror.
const TRIANGLE: &str = r#"<draw:custom-shape draw:style-name="gr1" draw:layer="layout" draw:name="T" svg:width="4cm" svg:height="2cm" draw:transform="rotate (0.5235987755982988) translate (8cm 6cm)"><text:p/><draw:enhanced-geometry svg:viewBox="0 0 21600 21600" draw:type="non-primitive" draw:enhanced-path="M 0 21600 L 21600 21600 0 0 Z N"/></draw:custom-shape>"#;

const PLAIN: [&str; 7] = ["polygon", "polyline", "path", "section", "circle", "regular", "box"];

const PICTURE: &str = r#"<draw:frame draw:style-name="gr1" draw:layer="layout" draw:name="Pic" svg:x="3cm" svg:y="3cm" svg:width="1.2in" svg:height="0.6in"><draw:image xlink:href="Pictures/corner.png" xlink:type="simple" xlink:show="embed" xlink:actuate="onLoad"><text:p/></draw:image></draw:frame>"#;

/// Writes a flip or any other number cell of the shape, whether it had the cell or not.
pub(crate) fn put(doc: &mut Document, id: u32, name: &str, value: f64) {
    let shape = shape_mut(doc, 0, id);
    let sheet = std::sync::Arc::make_mut(&mut shape.sheet);
    sheet.cells.insert(CellName::new(name), Cell::constant(Value::from_text(&value.to_string())));
}

pub(crate) fn shape_named<'a>(doc: &'a Document, name: &str) -> &'a Shape {
    doc.pages.get(0).unwrap().shapes.iter().find(|s| s.name_u.as_deref() == Some(name)).unwrap_or_else(|| panic!("no shape {name}")).as_ref()
}

pub(crate) fn id_of(o: &Open, name: &str) -> u32 {
    shape_named(&o.doc, name).id
}

/// The element of the shape called `name` in `content`: from its start tag to its end tag, or to the end of its start tag when it is empty.
pub(crate) fn element(content: &str, name: &str) -> String {
    let at = content.find(&format!(" draw:name=\"{name}\"")).unwrap_or_else(|| panic!("no element {name}: {content}"));
    let from = content[..at].rfind('<').expect("a start");
    let tag: String = content[from + 1..].chars().take_while(|c| !c.is_whitespace() && *c != '>' && *c != '/').collect();
    let open_end = from + content[from..].find('>').expect("the end of the start tag") + 1;
    if content[..open_end].ends_with("/>") {
        return content[from..open_end].to_owned();
    }
    let close = format!("</{tag}>");
    let to = from + content[from..].find(&close).expect("an end tag") + close.len();
    content[from..to].to_owned()
}

/// The start tag of an element.
pub(crate) fn start_tag(element: &str) -> &str {
    &element[..=element.find('>').expect("a start tag")]
}

/// The `draw:enhanced-geometry` start tag of an element.
pub(crate) fn geometry(element: &str) -> &str {
    let from = element.find("<draw:enhanced-geometry").unwrap_or_else(|| panic!("no geometry: {element}"));
    &element[from..from + element[from..].find('>').expect("its end") + 1]
}

pub(crate) fn attr(tag: &str, name: &str) -> Option<String> {
    let key = format!(" {name}=\"");
    let from = tag.find(&key)? + key.len();
    Some(tag[from..from + tag[from..].find('"')?].to_owned())
}

/// The angle of the `rotate` of a `draw:transform`, 0 for none.
fn rotation(element: &str) -> f64 {
    attr(start_tag(element), "draw:transform")
        .and_then(|t| t.split("rotate (").nth(1).and_then(|r| r.split(')').next()).and_then(|a| a.trim().parse().ok()))
        .unwrap_or(0.0)
}

pub(crate) fn same_turn(got: f64, want: f64, what: &str) {
    let d = (got - want).rem_euclid(2.0 * PI);
    assert!(d < 1e-9 || 2.0 * PI - d < 1e-9, "{what}: {got} against {want}");
}

pub(crate) fn flips(shape: &Shape) -> (f64, f64) {
    (num_of(shape, "FlipX"), num_of(shape, "FlipY"))
}

fn same_cells(a: &Shape, b: &Shape, names: &[&str], what: &str) {
    for name in names {
        let (x, y) = (num_of(a, name), num_of(b, name));
        assert!((x - y).abs() < 1e-8, "{what}: {name} is {x} in the session and {y} in the file");
    }
}

/// The rows of the `Geometry` sections of a shape as (section, row type, X, Y, A, B) numbers: what the session has and the file reads back.
fn outline(shape: &Shape) -> Vec<(u32, String, [f64; 4])> {
    let mut out = Vec::new();
    for section in shape.sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry") {
        for row in &section.rows {
            let n = |c: &str| row.cells.get(c).and_then(|x| x.value.as_ref()?.number()).unwrap_or(0.0);
            out.push((section.ix.unwrap_or(0), row.row_type.as_deref().unwrap_or("").to_owned(), [n("X"), n("Y"), n("A"), n("B")]));
        }
    }
    out
}

#[track_caller]
pub(crate) fn same_outline(a: &Shape, b: &Shape, what: &str) {
    let (x, y) = (outline(a), outline(b));
    assert_eq!(x.len(), y.len(), "{what}: {x:?} against {y:?}");
    for (p, q) in x.iter().zip(&y) {
        assert_eq!((p.0, &p.1), (q.0, &q.1), "{what}: {x:?} against {y:?}");
        for (m, n) in p.2.iter().zip(&q.2) {
            assert!((m - n).abs() < 1e-6, "{what}: {x:?} against {y:?}");
        }
    }
}

/// Saves `doc` into the file `o`; a second save of the same model is no edit; the file reads with no warning the file it was saved into does not read with (none of a stale or unread item; a
/// dimension line, a callout and a 3-D scene have their placeholder's).
#[track_caller]
pub(crate) fn saved(o: &Open, doc: &Document) -> (Written, Open) {
    let written = real(doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("the flip was refused: {e}"));
    assert!(written.edited, "a flip is an edit");
    let again = real(doc, &written.bytes, &written.index).unwrap_or_else(|e| panic!("not saved again: {e}"));
    assert!(!again.edited && again.bytes == written.bytes, "the same model saved again is no edit");
    let (read_doc, report) = read(&written.bytes, &diacraft_odg::Limits::default()).unwrap_or_else(|e| panic!("did not read: {e}"));
    let (_, before) = read(&o.bytes, &diacraft_odg::Limits::default()).unwrap_or_else(|e| panic!("did not read: {e}"));
    assert_eq!(format!("{:?}", report.warnings), format!("{:?}", before.warnings));
    (written, Open { bytes: Vec::new(), doc: read_doc, index: report.index })
}

/// A copy of the file for a look by another program, when `ODGSPLICEFLIP_OUT` names a folder.
pub(crate) fn keep_for_a_look(name: &str, bytes: &[u8]) {
    if let Ok(folder) = std::env::var("ODGSPLICEFLIP_OUT") {
        std::fs::write(std::path::Path::new(&folder).join(name), bytes).unwrap();
    }
}

pub(crate) fn drawing(shapes: &str) -> Drawing {
    Drawing::a4().auto(GR).page(shapes)
}

#[test]
fn v120_a_flip_of_a_custom_shape_is_its_mirrors_and_its_turn_negated_and_every_other_byte_stays() {
    let o = open(&drawing(TRIANGLE));
    keep_for_a_look("v120_before.odg", &o.bytes);
    let was = element(&part(&o.bytes, "content.xml"), "T");
    let before = shape_named(&o.doc, "T").clone();
    same_turn(num_of(&before, "Angle"), FRAC_PI_6, "the file reads");
    let mut doc = o.doc.clone();
    put(&mut doc, before.id, "FlipX", 1.0);
    let (written, back) = saved(&o, &doc);
    keep_for_a_look("v120.odg", &written.bytes);
    let after = element(&part(&written.bytes, "content.xml"), "T");
    assert_eq!(attr(geometry(&after), "draw:mirror-horizontal").as_deref(), Some("true"), "{after}");
    same_turn(rotation(&after), -FRAC_PI_6, "the turn beside one mirror");
    // Every other byte as it was: the mirror and the transform taken out, the two elements are one.
    let strip = |e: &str| {
        let t = attr(start_tag(e), "draw:transform").unwrap();
        e.replace(&format!(" draw:transform=\"{t}\""), "").replace(" draw:mirror-horizontal=\"true\"", "")
    };
    assert_eq!(strip(&after), strip(&was));
    let read = shape_named(&back.doc, "T");
    assert_eq!(flips(read), (1.0, 0.0));
    same_turn(num_of(read, "Angle"), FRAC_PI_6, "read back");
    same_cells(shape_named(&doc, "T"), read, &["PinX", "PinY", "Width", "Height"], "the frame");
    // The undo: the model as it was is the file's, and no edit of it.
    let undone = real(&o.doc, &o.bytes, &o.index).unwrap();
    assert!(!undone.edited && undone.bytes == o.bytes, "the undo saves as no edit");
}

#[test]
fn v120_every_mirror_state_of_a_turned_custom_shape_reads_back_as_the_session_holds_it() {
    for (h, v) in [(false, false), (true, false), (false, true), (true, true)] {
        let mirrors = format!(" draw:mirror-horizontal=\"{h}\" draw:mirror-vertical=\"{v}\"");
        let shape = TRIANGLE.replace(" draw:type=\"non-primitive\"", &format!(" draw:type=\"non-primitive\"{mirrors}"));
        let o = open(&drawing(&shape));
        let id = id_of(&o, "T");
        for (x, y) in [(false, false), (true, false), (false, true), (true, true)] {
            if (x, y) == (h, v) {
                continue;
            }
            let what = format!("mirrors {h} {v} to flips {x} {y}");
            let mut doc = o.doc.clone();
            put(&mut doc, id, "FlipX", f64::from(u8::from(x)));
            put(&mut doc, id, "FlipY", f64::from(u8::from(y)));
            let (written, back) = saved(&o, &doc);
            let after = element(&part(&written.bytes, "content.xml"), "T");
            for (name, want) in [("draw:mirror-horizontal", x), ("draw:mirror-vertical", y)] {
                assert_eq!(attr(geometry(&after), name).as_deref() == Some("true"), want, "{what}: {name} in {after}");
            }
            let read = shape_named(&back.doc, "T");
            assert_eq!(flips(read), (f64::from(u8::from(x)), f64::from(u8::from(y))), "{what}");
            same_turn(num_of(read, "Angle"), num_of(shape_named(&doc, "T"), "Angle"), &what);
            same_cells(shape_named(&doc, "T"), read, &["PinX", "PinY", "Width", "Height"], &what);
        }
    }
}

// ---- V121: the text of a custom shape -----------------------------------------------------------------------------------------------------------------------

#[test]
fn v121_a_word_on_a_custom_shape_flipped_top_to_bottom_is_written_upright() {
    let shape = r#"<draw:custom-shape draw:style-name="gr1" draw:layer="layout" draw:name="U" svg:x="3cm" svg:y="3cm" svg:width="4cm" svg:height="2cm"><text:p>UP</text:p><draw:enhanced-geometry svg:viewBox="0 0 21600 21600" draw:type="non-primitive" draw:enhanced-path="M 0 0 L 21600 0 21600 21600 0 21600 0 0 Z N"/></draw:custom-shape>"#;
    let o = open(&drawing(shape));
    let mut doc = o.doc.clone();
    put(&mut doc, id_of(&o, "U"), "FlipY", 1.0);
    let (written, back) = saved(&o, &doc);
    keep_for_a_look("v121.odg", &written.bytes);
    let after = element(&part(&written.bytes, "content.xml"), "U");
    let g = geometry(&after);
    assert_eq!(attr(g, "draw:mirror-vertical").as_deref(), Some("true"), "{after}");
    assert_eq!(attr(g, "draw:text-rotate-angle").as_deref(), Some("180"), "{after}");
    assert!(after.contains("<text:p>UP</text:p>"), "{after}");
    let read = shape_named(&back.doc, "U");
    assert_eq!(flips(read), (0.0, 1.0));
    assert_eq!(num_of(read, "TxtAngle"), 0.0);
}

// ---- V122: a plain element, rewritten in place, and its connector --------------------------------------------------------------------------------------------

/// `R`, a `draw:rect` named by a connector at its right middle (glue id 1), on a style a second rectangle shares.
fn rect_and_connector(extra: &str) -> String {
    let r = format!(
        r#"<draw:rect draw:style-name="gr1" draw:text-style-name="P1" draw:layer="layout" draw:name="R" xml:id="id1" draw:id="id1" svg:x="3cm" svg:y="3cm" svg:width="4cm" svg:height="2cm"{extra}><text:p text:style-name="P1">A</text:p></draw:rect>"#
    );
    let s = r#"<draw:rect draw:style-name="gr1" draw:layer="layout" draw:name="S" svg:x="3cm" svg:y="8cm" svg:width="4cm" svg:height="2cm"/>"#;
    let c = r#"<draw:connector draw:style-name="gr1" draw:layer="layout" draw:name="C" svg:x1="12cm" svg:y1="4cm" svg:x2="7cm" svg:y2="4cm" draw:end-shape="id1" draw:end-glue-point="1" svg:d="M 12000 4000 L 7000 4000" svg:viewBox="0 0 12001 4001"><text:p/></draw:connector>"#;
    format!("{r}{s}{c}")
}

fn rect_drawing(extra: &str) -> Drawing {
    let p1 = r#"<style:style style:name="P1" style:family="paragraph"/>"#;
    Drawing::a4().auto(&format!("{GR}{p1}")).page(&rect_and_connector(extra))
}

/// The style named `name` among the automatic styles of `content`, as its element.
pub(crate) fn style(content: &str, name: &str) -> String {
    let at = content.find(&format!("<style:style style:name=\"{name}\"")).unwrap_or_else(|| panic!("no style {name}: {content}"));
    let open_end = at + content[at..].find('>').unwrap() + 1;
    if content[..open_end].ends_with("/>") {
        return content[at..open_end].to_owned();
    }
    content[at..at + content[at..].find("</style:style>").unwrap() + "</style:style>".len()].to_owned()
}

/// The rows the connections of the first page glue to, by the target's name.
pub(crate) fn connected(doc: &Document) -> Vec<(String, u32)> {
    let page = doc.pages.get(0).unwrap();
    page.connects
        .iter()
        .map(|c| {
            let target = page.shapes.iter().find(|s| s.id == c.to_sheet).expect("a target").name_u.as_deref().unwrap_or("").to_owned();
            (target, c.to_part.and_then(|p| p.checked_sub(100)).expect("a row"))
        })
        .collect()
}

#[test]
fn v122_a_flipped_rectangle_of_the_file_is_rewritten_in_place_as_a_custom_shape_and_its_connector_glued_beside_one_flip() {
    let o = open(&rect_drawing(""));
    keep_for_a_look("v122_before.odg", &o.bytes);
    let before = part(&o.bytes, "content.xml");
    let was = element(&before, "R");
    let glued = connected(&o.doc);
    assert_eq!(glued, [("R".to_owned(), 3)], "the right middle is row 3 with no flip");
    let mut doc = o.doc.clone();
    put(&mut doc, id_of(&o, "R"), "FlipX", 1.0);
    let (written, back) = saved(&o, &doc);
    keep_for_a_look("v122.odg", &written.bytes);
    let content = part(&written.bytes, "content.xml");
    let after = element(&content, "R");
    assert!(after.starts_with("<draw:custom-shape ") && after.ends_with("</draw:custom-shape>"), "{after}");
    for kept in [
        "draw:text-style-name=\"P1\"",
        "draw:layer=\"layout\"",
        "draw:name=\"R\"",
        "xml:id=\"id1\"",
        "draw:id=\"id1\"",
        "svg:x=\"3cm\"",
        "svg:y=\"3cm\"",
        "svg:width=\"4cm\"",
        "svg:height=\"2cm\"",
    ] {
        assert!(start_tag(&after).contains(kept), "{kept} in {after}");
    }
    assert!(after.contains("<text:p text:style-name=\"P1\">A</text:p>"), "the paragraph byte for byte: {after}");
    let g = geometry(&after);
    assert_eq!(attr(g, "draw:mirror-horizontal").as_deref(), Some("true"), "{after}");
    assert_eq!(attr(g, "draw:mirror-vertical"), None, "{after}");
    assert_eq!(attr(g, "draw:type").as_deref(), Some("non-primitive"), "{after}");
    assert_eq!(attr(g, "svg:viewBox").as_deref(), Some("0 0 21600 21600"), "{after}");
    let path = attr(g, "draw:enhanced-path").expect("a path");
    assert!(path.starts_with("M 0 21600 L"), "the rectangle: {path}");
    assert!(!was.contains("mirror") && !after.contains("draw:corner"), "{after}");
    // Its own copy of the style, with the frame kept from fitting its text; the style the other rectangle shares is as it was.
    let own = attr(start_tag(&after), "draw:style-name").expect("a style");
    assert_ne!(own, "gr1", "{after}");
    assert!(style(&content, &own).contains("draw:auto-grow-height=\"false\""), "{content}");
    assert_eq!(style(&content, "gr1"), style(&before, "gr1"), "the shared style as it was");
    assert!(element(&content, "S").contains("draw:style-name=\"gr1\""), "{content}");
    // The connector's glue id beside one flip: the right middle is row 3 and glue id 3.
    let connector = element(&content, "C");
    assert_eq!(attr(start_tag(&connector), "draw:end-glue-point").as_deref(), Some("3"), "{connector}");
    let read = shape_named(&back.doc, "R");
    assert_eq!(flips(read), (1.0, 0.0));
    assert_eq!(num_of(read, "Angle"), 0.0);
    same_cells(shape_named(&doc, "R"), read, &["PinX", "PinY", "Width", "Height"], "the frame");
    same_outline(shape_named(&doc, "R"), read, "the outline");
    assert_eq!(connected(&back.doc), glued, "the connector glued to the same row");
}

/// The rounded corners of a rectangle of the file are drawn in the path as quarter ellipses of the radius.
#[test]
fn v122_the_corner_radius_of_a_flipped_rectangle_is_drawn_in_its_path_as_quarter_ellipses() {
    let o = open(&rect_drawing(" draw:corner-radius=\"0.2cm\""));
    let was = shape_named(&o.doc, "R").clone();
    assert!(num_of(&was, "Rounding") > 0.0);
    let mut doc = o.doc.clone();
    put(&mut doc, was.id, "FlipX", 1.0);
    let (written, back) = saved(&o, &doc);
    keep_for_a_look("v122_rounded.odg", &written.bytes);
    let after = element(&part(&written.bytes, "content.xml"), "R");
    assert!(!after.contains("draw:corner-radius"), "{after}");
    let path = attr(geometry(&after), "draw:enhanced-path").expect("a path");
    let tokens: Vec<&str> = path.split_ascii_whitespace().collect();
    // Four arcs, each on the box of a circle of 0.2 cm: 2 * 0.2 / 4 * 21600 wide and 2 * 0.2 / 2 * 21600 high.
    let arcs: Vec<&[&str]> = tokens.iter().enumerate().filter(|(_, t)| matches!(**t, "A" | "W")).map(|(i, _)| &tokens[i + 1..i + 9]).collect();
    assert_eq!(arcs.len(), 4, "{path}");
    for arc in arcs {
        let n: Vec<f64> = arc.iter().map(|t| t.parse().unwrap()).collect();
        assert!(((n[2] - n[0]) - 2.0 * 0.2 / 4.0 * 21600.0).abs() < 0.01, "{path}");
        assert!(((n[3] - n[1]) - 2.0 * 0.2 / 2.0 * 21600.0).abs() < 0.01, "{path}");
    }
    let read = shape_named(&back.doc, "R");
    same_cells(shape_named(&doc, "R"), read, &["Rounding"], "the rounding");
    same_outline(shape_named(&doc, "R"), read, "the outline");
}

/// A save, a reopen and a move: only the frame attributes of `R` change, and the connector stays glued.
#[test]
fn v122_a_move_after_the_reopen_changes_only_the_frame_of_the_rewritten_shape() {
    let o = open(&rect_drawing(""));
    let mut doc = o.doc.clone();
    put(&mut doc, id_of(&o, "R"), "FlipX", 1.0);
    let (written, _) = saved(&o, &doc);
    let again = open_bytes(written.bytes.clone());
    let mut moved = again.doc.clone();
    let id = id_of(&again, "R");
    let pin = num_of(shape_named(&moved, "R"), "PinX");
    put(&mut moved, id, "PinX", pin + 1.0);
    let (second, back) = saved(&again, &moved);
    let (a, b) = (element(&part(&written.bytes, "content.xml"), "R"), element(&part(&second.bytes, "content.xml"), "R"));
    assert_eq!(a.replace("svg:x=\"3cm\"", ""), b.replace(&format!("svg:x=\"{}\"", attr(start_tag(&b), "svg:x").unwrap()), ""), "only svg:x moved");
    let read = shape_named(&back.doc, "R");
    assert!((num_of(read, "PinX") - (pin + 1.0)).abs() < 1e-8, "the move reads back an inch further: {} against {}", num_of(read, "PinX"), pin + 1.0);
    assert_eq!(connected(&back.doc), [("R".to_owned(), 3)]);
    assert_eq!(flips(shape_named(&back.doc, "R")), (1.0, 0.0));
}

// ---- V123: the other plain kinds ------------------------------------------------------------------------------------------------------------------------------

fn plain_kinds() -> String {
    let frame = |x: f64| format!("svg:x=\"{x}cm\" svg:y=\"3cm\" svg:width=\"3cm\" svg:height=\"2cm\"");
    let common = |name: &str| format!("draw:style-name=\"gr1\" draw:text-style-name=\"P1\" draw:layer=\"layout\" draw:name=\"{name}\"");
    [
        format!("<draw:polygon {} {} svg:viewBox=\"0 0 3000 2000\" draw:points=\"0,2000 1000,0 3000,2000\"><text:p/></draw:polygon>", common("polygon"), frame(1.0)),
        format!("<draw:polyline {} {} svg:viewBox=\"0 0 3000 2000\" draw:points=\"0,2000 1000,0 3000,2000\"><text:p/></draw:polyline>", common("polyline"), frame(5.0)),
        format!("<draw:path {} {} svg:viewBox=\"0 0 3000 2000\" svg:d=\"M 0 2000 C 0 0 1000 0 3000 500 L 3000 2000 Z\"><text:p/></draw:path>", common("path"), frame(9.0)),
        format!("<draw:ellipse {} {} draw:kind=\"section\" draw:start-angle=\"0\" draw:end-angle=\"90\"><text:p/></draw:ellipse>", common("section"), frame(13.0)),
        format!("<draw:circle {} svg:cx=\"3cm\" svg:cy=\"10cm\" svg:r=\"1cm\"><text:p/></draw:circle>", common("circle")),
        format!("<draw:regular-polygon {} svg:x=\"6cm\" svg:y=\"9cm\" svg:width=\"2cm\" svg:height=\"2cm\" draw:corners=\"5\" draw:concave=\"false\"><text:p/></draw:regular-polygon>", common("regular")),
        format!("<draw:frame {} svg:x=\"9cm\" svg:y=\"9cm\" svg:width=\"3cm\" svg:height=\"2cm\"><draw:text-box><text:p>T</text:p></draw:text-box></draw:frame>", common("box")),
    ]
    .concat()
}

#[test]
fn v123_a_flip_top_to_bottom_of_every_plain_kind_writes_a_mirrored_custom_shape_that_reads_back_as_the_session_has_it() {
    let p1 = r#"<style:style style:name="P1" style:family="paragraph"/>"#;
    let o = open(&Drawing::a4().auto(&format!("{GR}{p1}")).page(&plain_kinds()));
    keep_for_a_look("v123_before.odg", &o.bytes);
    let mut doc = o.doc.clone();
    for name in PLAIN {
        put(&mut doc, id_of(&o, name), "FlipY", 1.0);
    }
    let (written, back) = saved(&o, &doc);
    keep_for_a_look("v123.odg", &written.bytes);
    let content = part(&written.bytes, "content.xml");
    for name in PLAIN {
        let after = element(&content, name);
        assert!(after.starts_with("<draw:custom-shape "), "{name}: {after}");
        let g = geometry(&after);
        assert_eq!(attr(g, "draw:mirror-vertical").as_deref(), Some("true"), "{name}: {after}");
        for gone in [
            "draw:points",
            "draw:kind",
            "draw:start-angle",
            "draw:end-angle",
            "svg:cx",
            "svg:cy",
            "svg:r=",
            "draw:corners",
            "draw:concave",
            "<draw:text-box",
        ] {
            assert!(!after.contains(gone), "{name}: {gone} in {after}");
        }
        assert!(attr(start_tag(&after), "svg:viewBox").is_none() && attr(start_tag(&after), "svg:d").is_none(), "{name}: {after}");
        let read = shape_named(&back.doc, name);
        assert_eq!(flips(read), (0.0, 1.0), "{name}");
        same_cells(shape_named(&doc, name), read, &["PinX", "PinY", "Width", "Height"], name);
        same_outline(shape_named(&doc, name), read, name);
    }
    let line = element(&content, "polyline");
    let path = attr(geometry(&line), "draw:enhanced-path").unwrap();
    assert!(path.contains(" F N") || path.ends_with(" F"), "the polyline stays unfilled: {path}");
    let curve = attr(geometry(&element(&content, "path")), "draw:enhanced-path").unwrap();
    assert!(curve.contains(" C "), "the curve is a curve and not the placeholder box: {curve}");
    let slice = attr(geometry(&element(&content, "section")), "draw:enhanced-path").unwrap();
    assert!(slice.contains(" A ") || slice.contains(" W "), "the section's arc: {slice}");
    let boxed = element(&content, "box");
    assert!(boxed.contains("<text:p>T</text:p>"), "the word moved into the custom shape: {boxed}");
    assert_eq!(shape_named(&back.doc, "box").text.as_ref().map(|t| t.parts.len()), Some(1));
}

// ---- V124: pictures -------------------------------------------------------------------------------------------------------------------------------------------

/// A PNG 4 by 2 pixels, grey but for the red pixel at its top-left corner.
fn corner_png() -> Vec<u8> {
    use std::io::Write;
    let mut raw = Vec::new();
    for row in 0..2u8 {
        raw.push(0);
        for col in 0..4u8 {
            raw.extend(if row == 0 && col == 0 { [255u8, 0, 0] } else { [160, 160, 160] });
        }
    }
    let mut z = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
    z.write_all(&raw).unwrap();
    let idat = z.finish().unwrap();
    let chunk = |kind: &[u8; 4], data: &[u8]| {
        let mut out = (data.len() as u32).to_be_bytes().to_vec();
        out.extend(kind);
        out.extend(data);
        let mut crc = crc32fast::Hasher::new();
        crc.update(kind);
        crc.update(data);
        out.extend(crc.finalize().to_be_bytes());
        out
    };
    let mut png = vec![0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
    png.extend(chunk(b"IHDR", &[0, 0, 0, 4, 0, 0, 0, 2, 8, 2, 0, 0, 0]));
    png.extend(chunk(b"IDAT", &idat));
    png.extend(chunk(b"IEND", &[]));
    png
}

/// The picture, and a rectangle that shares its style.
fn picture_drawing() -> Drawing {
    let sharing = r#"<draw:rect draw:style-name="gr1" draw:layer="layout" draw:name="Q" svg:x="9cm" svg:y="3cm" svg:width="2cm" svg:height="1cm"/>"#;
    let mut d = drawing(&format!("{PICTURE}{sharing}"));
    d.files.push(("Pictures/corner.png".to_owned(), corner_png()));
    d
}

/// The `style:mirror` of the automatic style the picture's frame names, `None` for no such attribute.
fn mirror_of(content: &str) -> Option<String> {
    let frame = element(content, "Pic");
    let name = attr(start_tag(&frame), "draw:style-name").expect("a style");
    attr(&style(content, &name), "style:mirror")
}

#[test]
fn v124_a_flipped_picture_of_the_file_is_written_mirrored_horizontally_a_vertical_flip_with_a_half_turn() {
    let o = open(&picture_drawing());
    keep_for_a_look("v124_before.odg", &o.bytes);
    let id = id_of(&o, "Pic");
    let cases = [("x", (1.0, 0.0), Some("horizontal"), 0.0), ("y", (0.0, 1.0), Some("horizontal"), PI), ("xy", (1.0, 1.0), None, PI)];
    for (what, (x, y), mirror, turn) in cases {
        let mut doc = o.doc.clone();
        put(&mut doc, id, "FlipX", x);
        put(&mut doc, id, "FlipY", y);
        let (written, back) = saved(&o, &doc);
        keep_for_a_look(&format!("v124_{what}.odg"), &written.bytes);
        let content = part(&written.bytes, "content.xml");
        assert_eq!(mirror_of(&content).as_deref(), mirror, "{what}: {content}");
        let frame = element(&content, "Pic");
        assert!(frame.starts_with("<draw:frame ") && frame.contains("<draw:image "), "{what}: {frame}");
        same_turn(rotation(&frame), turn, what);
        let own = attr(start_tag(&frame), "draw:style-name").unwrap();
        if mirror.is_some() {
            assert_ne!(own, "gr1", "{what}: a copy of the shared style: {content}");
        }
        assert!(!style(&content, "gr1").contains("style:mirror"), "{what}: {content}");
        assert!(element(&content, "Q").contains("draw:style-name=\"gr1\""), "{what}: {content}");
        let read = shape_named(&back.doc, "Pic");
        assert_eq!(flips(read), (x, y), "{what}: DiaCraft reads back what the session had");
        same_turn(num_of(read, "Angle"), num_of(shape_named(&doc, "Pic"), "Angle"), what);
        same_cells(shape_named(&doc, "Pic"), read, &["PinX", "PinY", "Width", "Height"], what);
    }
    let undone = real(&o.doc, &o.bytes, &o.index).unwrap();
    assert!(!undone.edited, "the undo saves as no edit");
}

/// A picture of the file turned 30 degrees and flipped: the transform's turn is the page turn (plus a half turn for a top-to-bottom flip), never negated.
#[test]
fn v124_a_turned_picture_flipped_keeps_its_turn_and_flips_through_a_reopen() {
    let turned = PICTURE.replace("svg:x=\"3cm\" svg:y=\"3cm\"", "draw:transform=\"rotate (0.5235987755982988) translate (5cm 8cm)\"");
    let mut d = drawing(&turned);
    d.files.push(("Pictures/corner.png".to_owned(), corner_png()));
    let o = open(&d);
    let id = id_of(&o, "Pic");
    for (x, y) in [(1.0, 0.0), (0.0, 1.0), (1.0, 1.0)] {
        let mut doc = o.doc.clone();
        put(&mut doc, id, "FlipX", x);
        put(&mut doc, id, "FlipY", y);
        let (written, back) = saved(&o, &doc);
        keep_for_a_look(&format!("v124_turned_{x}_{y}.odg"), &written.bytes);
        let frame = element(&part(&written.bytes, "content.xml"), "Pic");
        same_turn(rotation(&frame), FRAC_PI_6 + if y == 1.0 { PI } else { 0.0 }, "the page turn");
        let read = shape_named(&back.doc, "Pic");
        assert_eq!(flips(read), (x, y));
        same_turn(num_of(read, "Angle"), FRAC_PI_6, "read back");
        same_cells(shape_named(&doc, "Pic"), read, &["PinX", "PinY", "Width", "Height"], "the frame");
    }
}

/// Another program's `style:mirror="vertical"` is read as `FlipY` (the standard), and the next flip writes the horizontal form.
#[test]
fn a_style_mirror_another_program_wrote_reads_as_the_flip_the_standard_says() {
    for (value, want) in [
        ("horizontal", (1.0, 0.0)),
        ("vertical", (0.0, 1.0)),
        ("horizontal vertical", (1.0, 1.0)),
        ("horizontal-on-odd", (0.0, 0.0)),
        ("horizontal-on-even", (0.0, 0.0)),
        ("none", (0.0, 0.0)),
    ] {
        let auto = format!(
            "{GR}<style:style style:name=\"gr2\" style:family=\"graphic\"><style:graphic-properties style:mirror=\"{value}\"/></style:style>"
        );
        let mut d = Drawing::a4().auto(&auto).page(&PICTURE.replace("draw:style-name=\"gr1\"", "draw:style-name=\"gr2\""));
        d.files.push(("Pictures/corner.png".to_owned(), corner_png()));
        let o = open(&d);
        assert_eq!(flips(shape_named(&o.doc, "Pic")), want, "{value}");
        let again = real(&o.doc, &o.bytes, &o.index).unwrap();
        assert!(!again.edited, "{value}: no edit");
    }
}

// ---- V126: lines, extrusions and a flip the transform holds ------------------------------------------------------------------------------------------------------

#[test]
fn v126_a_flip_of_a_connector_rides_in_data_and_an_extrusion_takes_the_mirror() {
    let connector = r#"<draw:connector draw:style-name="gr1" draw:layer="layout" draw:name="C" svg:x1="2cm" svg:y1="2cm" svg:x2="6cm" svg:y2="4cm" svg:d="M 2000 2000 L 6000 4000" svg:viewBox="0 0 6001 4001"><text:p/></draw:connector>"#;
    let extrusion = r#"<draw:custom-shape draw:style-name="gr1" draw:layer="layout" draw:name="E" svg:x="3cm" svg:y="8cm" svg:width="4cm" svg:height="2cm"><text:p/><draw:enhanced-geometry svg:viewBox="0 0 21600 21600" draw:extrusion="true" draw:type="non-primitive" draw:enhanced-path="M 0 0 L 21600 0 21600 21600 Z N"/></draw:custom-shape>"#;
    let o = open(&drawing(&format!("{connector}{extrusion}")));
    let mut doc = o.doc.clone();
    put(&mut doc, id_of(&o, "C"), "FlipX", 1.0);
    put(&mut doc, id_of(&o, "E"), "FlipX", 1.0);
    let (written, back) = saved(&o, &doc);
    let content = part(&written.bytes, "content.xml");
    let e = element(&content, "E");
    assert_eq!(attr(geometry(&e), "draw:mirror-horizontal").as_deref(), Some("true"), "{e}");
    assert!(attr(geometry(&e), "draw:extrusion").is_some(), "{e}");
    assert_eq!(flips(shape_named(&back.doc, "E")), (1.0, 0.0));
    assert_eq!(flips(shape_named(&back.doc, "C")), (1.0, 0.0), "the line's flip rides");
}

#[test]
fn v126_a_flip_the_transform_holds_taken_off_is_a_custom_shape_with_no_flipping_term() {
    let shape = r#"<draw:rect draw:style-name="gr1" draw:layer="layout" draw:name="F" svg:width="4cm" svg:height="2cm" draw:transform="scale (1 -1) translate (3cm 9cm)"/>"#;
    let o = open(&drawing(shape));
    assert_eq!(flips(shape_named(&o.doc, "F")).1, 1.0);
    let mut doc = o.doc.clone();
    put(&mut doc, id_of(&o, "F"), "FlipY", 0.0);
    let (written, back) = saved(&o, &doc);
    keep_for_a_look("v126_unflip.odg", &written.bytes);
    let after = element(&part(&written.bytes, "content.xml"), "F");
    assert!(after.starts_with("<draw:custom-shape "), "{after}");
    assert!(!after.contains("mirror-vertical=\"true\"") && !after.contains("mirror-horizontal=\"true\""), "{after}");
    assert!(!attr(start_tag(&after), "draw:transform").unwrap_or_default().contains("scale"), "{after}");
    let read = shape_named(&back.doc, "F");
    assert_eq!(flips(read), (0.0, 0.0));
    same_cells(shape_named(&doc, "F"), read, &["PinX", "PinY", "Width", "Height"], "the frame");
}
