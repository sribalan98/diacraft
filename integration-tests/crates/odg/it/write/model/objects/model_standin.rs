//! **A copy writes a stand-in `draw:custom-shape` for an object DiaCraft keeps no element of, and the stand-in holds only what ODF allows there** (ODF 1.4 Part 3 §10.6.1; the schema's
//! `draw-custom-shape`). What the object held beside (a callout's point, a 3-D scene's camera, lights and solids, a frame's image map or contour) rides in DiaCraft's data, so that a read of the copy gives what it
//! gave before.
//!
//! Every file made is also held to the ODF 1.4 RelaxNG schema when `ODF_SCHEMA_RNG` names it (`model_safe::schema_errors`).
//!
//! **A callout, a dimension line and a 3-D scene are written as their own elements again** (`model_objects.rs`), so a callout and a scene here are made stand-ins by an outline
//! drawn on them (a `Geometry` section the element cannot say); a form control is always a stand-in.

use diacraft_container::xml::{El, Node};
use diacraft_doc::{Document, RawNode, Shape, TextPart};
use diacraft_odg::{Limits, WriteOptions, read, write_with};

use crate::write::model::plan::model_safe::schema_errors;
use crate::write::plan::write_core::{open, part};
use crate::write::plan::write_splice_flip::{drawing, id_of, shape_named};
use crate::write::plan::write_splice_flip2::{row, with_rows};

/// The attributes of ODF's namespaces a `draw:custom-shape` takes.
const ATTRIBUTES: [&str; 23] = [
    "draw:caption-id",
    "draw:class-names",
    "draw:data",
    "draw:engine",
    "draw:id",
    "draw:layer",
    "draw:name",
    "draw:style-name",
    "draw:text-style-name",
    "draw:transform",
    "draw:z-index",
    "presentation:class-names",
    "presentation:style-name",
    "svg:height",
    "svg:width",
    "svg:x",
    "svg:y",
    "table:end-cell-address",
    "table:end-x",
    "table:end-y",
    "table:table-background",
    "text:anchor-page-number",
    "xml:id",
];

/// The elements it holds, in the order it takes them: each group may repeat, and no group comes before one above it.
const CHILDREN: [&[&str]; 6] = [
    &["svg:title"],
    &["svg:desc"],
    &["office:event-listeners"],
    &["draw:glue-point"],
    &["text:p", "text:list", "table:table"],
    &["draw:enhanced-geometry"],
];

/// The prefixes the test files and the writer give ODF's own namespaces.
const STANDARD: [&str; 12] = ["draw", "svg", "text", "table", "presentation", "dr3d", "style", "xlink", "office", "fo", "form", "xml"];

/// What a read of a copy gives of the shape `Q`: its attributes kept, the names of the elements kept, and its words.
#[derive(Debug, PartialEq, Eq)]
struct Held {
    attributes: Vec<(String, String)>,
    elements: Vec<String>,
    words: String,
}

/// What is done to the shape before it is copied.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Edit {
    /// Nothing.
    Nothing,
    /// An outline drawn on it: a callout or a scene whose `Geometry` section is no longer none cannot be written as its element.
    Outline,
}

fn standard(name: &str) -> bool {
    name.split_once(':').is_none_or(|(prefix, _)| STANDARD.contains(&prefix))
}

/// The element whose `draw:name` is `name`, at any depth.
fn named<'a>(el: &'a El, name: &str) -> Option<&'a El> {
    if el.attrs.iter().any(|(k, v)| k == "draw:name" && v == name) {
        return Some(el);
    }
    el.children.iter().find_map(|n| if let Node::El(child) = n { named(child, name) } else { None })
}

/// What of the stand-in `el` ODF does not allow a custom shape.
fn disallowed(el: &El) -> Vec<String> {
    let mut found: Vec<String> =
        el.attrs.iter().map(|(k, _)| k).filter(|k| !k.starts_with("xmlns") && standard(k) && !ATTRIBUTES.contains(&k.as_str())).cloned().collect();
    let mut at = 0usize;
    for node in &el.children {
        let Node::El(child) = node else { continue };
        if !standard(&child.name) {
            continue;
        }
        match CHILDREN.iter().position(|group| group.contains(&child.name.as_str())) {
            Some(group) if group >= at => at = group,
            Some(_) => found.push(format!("{} out of its order", child.name)),
            None => found.push(child.name.clone()),
        }
    }
    found
}

fn held(shape: &Shape) -> Held {
    let kept = shape.ext.get().map(|data| data.odf.kept.clone()).unwrap_or_default();
    let mut attributes: Vec<(String, String)> = kept.raw.iter().map(|(k, v)| (k.to_owned(), v.to_owned())).collect();
    // (An element's attributes have no order.)
    attributes.sort();
    let elements = kept.kept.iter().filter_map(|p| if let RawNode::Element(e) = &p.node { Some(e.name.to_string()) } else { None }).collect();
    let words =
        shape.text.iter().flat_map(|t| t.parts.iter()).filter_map(|p| if let TextPart::Chars(c) = p { Some(c.to_string()) } else { None }).collect();
    Held { attributes, elements, words }
}

/// The copy of `doc` as a new drawing: held to the schema, its stand-in `Q` holding only what ODF allows, and read again.
#[track_caller]
fn copied(doc: &Document, what: &str) -> (Document, Held) {
    let written = write_with(doc, None, &WriteOptions::default()).unwrap_or_else(|e| panic!("{what}: {e}"));
    let content = part(&written.bytes, "content.xml");
    let root = diacraft_container::xml::parse(content.as_bytes()).unwrap();
    let el = named(&root, "Q").unwrap_or_else(|| panic!("{what}: no shape Q: {content}"));
    assert_eq!(el.name, "draw:custom-shape", "{what}: {content}");
    assert_eq!(disallowed(el), Vec::<String>::new(), "{what}: {content}");
    if let Some(checked) = schema_errors(&written.bytes, &format!("standin {what}")) {
        checked.unwrap_or_else(|e| panic!("{what}: not valid ODF 1.4:\n{e}\n{content}"));
    }
    let (back, _) = read(&written.bytes, &Limits::default()).unwrap_or_else(|e| panic!("{what} did not read: {e}"));
    let found = held(shape_named(&back, "Q"));
    (back, found)
}

/// The copy of the drawing that holds `shape` (edited first by `edit`), and the copy of that copy: both give `attributes`, `elements` among the kept elements, and `words`.
#[track_caller]
fn assert_copied(shape: &str, edit: Edit, what: &str, attributes: &[(&str, &str)], elements: &[&str], words: &str) {
    let o = open(&drawing(shape));
    let mut doc = o.doc.clone();
    match edit {
        Edit::Nothing => {}
        Edit::Outline => with_rows(
            &mut doc,
            id_of(&o, "Q"),
            vec![row("MoveTo", 1, &[("X", 0.0), ("Y", 0.0)], None), row("LineTo", 2, &[("X", 1.0), ("Y", 1.0)], None)],
        ),
    }
    let (back, first) = copied(&doc, what);
    for (name, value) in attributes {
        assert!(first.attributes.iter().any(|(k, v)| k == name && v == value), "{what}: {name} is read back: {first:?}");
    }
    for name in elements {
        assert!(first.elements.iter().any(|e| e == name), "{what}: {name} is read back: {first:?}");
    }
    assert_eq!(first.words, words, "{what}: {first:?}");
    let (_, second) = copied(&back, &format!("{what} twice"));
    assert_eq!(second, first, "{what}: a copy of the copy gives the same");
}

#[test]
fn the_copy_of_a_callout_holds_its_point_in_diacrafts_data_and_its_words_before_the_geometry() {
    let shape = r#"<draw:caption draw:style-name="gr1" draw:layer="layout" draw:name="Q" svg:x="1in" svg:y="2in" svg:width="2in" svg:height="1in" draw:caption-point-x="-0.5in" draw:caption-point-y="2in"><text:p>CAP</text:p></draw:caption>"#;
    // (The words a copy reads back hold the empty paragraph the writer gives a new custom shape before the callout's own.)
    assert_copied(shape, Edit::Outline, "callout", &[("draw:caption-point-x", "-0.5in"), ("draw:caption-point-y", "2in")], &[], "\nCAP");
}

#[test]
fn the_copy_of_a_3d_scene_holds_its_camera_lights_and_solids_in_diacrafts_data() {
    let shape = r##"<dr3d:scene draw:style-name="gr1" draw:layer="layout" draw:name="Q" svg:x="1in" svg:y="2in" svg:width="2.5in" svg:height="2.5in" dr3d:projection="parallel" dr3d:shade-mode="flat"><dr3d:light dr3d:diffuse-color="#ffffff" dr3d:direction="(0 0 1)" dr3d:enabled="true"/><dr3d:extrude draw:style-name="gr1" svg:viewBox="0 0 3000 2000" svg:d="M0 0 L0 2000 3000 2000 Z"/></dr3d:scene>"##;
    assert_copied(
        shape,
        Edit::Outline,
        "scene",
        &[("dr3d:projection", "parallel"), ("dr3d:shade-mode", "flat")],
        &["dr3d:light", "dr3d:extrude"],
        "",
    );
}

#[test]
fn the_copy_of_a_form_control_holds_its_name_of_the_control_in_diacrafts_data() {
    let shape = r#"<draw:control draw:style-name="gr1" draw:layer="layout" draw:name="Q" draw:control="control1" svg:x="1cm" svg:y="1cm" svg:width="3cm" svg:height="1cm"/>"#;
    assert_copied(shape, Edit::Nothing, "control", &[("draw:control", "control1")], &[], "");
}
