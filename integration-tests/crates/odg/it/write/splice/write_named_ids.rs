//! Item 5: **a shape of the file that a formula names keeps its `ID` through a save into the file.** The reader numbers shapes by their place on
//! the page, so a shape put before a named one, or a formula of a new shape that names a shape of the file, needs the `ID` written where the reader takes it: `diacraft:id` on the shape's own automatic
//! style (a copy first when another element names the style too), or in a group's entry of DiaCraft's document file.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, Shape};
use diacraft_odg::WriteError;

use crate::package::flat::Flat;
use crate::package::flat_write::save;
use crate::support::drawing::Drawing;
use crate::write::plan::write_core::{Open, custom, drawing_of, open, open_bytes, part, real};
use crate::write::shapes::write_new::{connector, glue_part, push_shape, rectangle};

const PAGE_HEIGHT_CM: f64 = 29.7;

/// A formula cell as the file reader gives one.
fn formula(text: &str) -> Cell {
    Cell::read(Some(text), Some("1"), None, None, &mut 1_000)
}

/// The shapes of the first page and below, in the pre-order of the file.
fn all(doc: &Document) -> Vec<&Shape> {
    let mut out = Vec::new();
    let mut stack: Vec<&Arc<Shape>> = doc.pages.get(0).unwrap().shapes.iter().rev().collect();
    while let Some(s) = stack.pop() {
        out.push(&**s);
        stack.extend(s.children.iter().rev());
    }
    out
}

fn named<'a>(doc: &'a Document, name: &str) -> &'a Shape {
    all(doc).into_iter().find(|s| s.name.as_deref() == Some(name)).unwrap_or_else(|| panic!("no shape {name}"))
}

/// The shape the `Ref` formula of the shape `holder` names, as a name: what the formula resolves to.
fn resolves(doc: &Document, holder: &str) -> String {
    let h = named(doc, holder);
    let text = h.sheet.cell("Ref").and_then(|c| c.formula.text()).unwrap_or_else(|| panic!("{holder} has no formula"));
    let digits: String = text.split("Sheet.").nth(1).unwrap_or_default().chars().take_while(char::is_ascii_digit).collect();
    let id: u32 = digits.parse().unwrap_or_else(|_| panic!("{holder}: no number in {text}"));
    let to = all(doc).into_iter().find(|s| s.id == id).unwrap_or_else(|| panic!("{holder}: {text} names no shape"));
    to.name.as_deref().unwrap_or_default().to_owned()
}

/// Puts the formula `Sheet.<id of target>!Width` in the cell `Ref` of the shape `holder` of the model.
fn tie(doc: &mut Document, holder: &str, target: &str) {
    let id = named(doc, target).id;
    let holder_id = named(doc, holder).id;
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    let at = page.shapes.iter().position(|s| s.id == holder_id).expect("the holder is a shape of the page");
    let shape = Arc::make_mut(page.shapes.get_mut(at).unwrap());
    Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new("Ref"), formula(&format!("Sheet.{id}!Width")));
}

/// Moves the shape the model has last on the page to the front of the page's list: a shape put first.
fn last_to_front(doc: &mut Document) {
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    let mut shapes: Vec<Arc<Shape>> = page.shapes.iter().cloned().collect();
    let last = shapes.pop().expect("a shape");
    shapes.insert(0, last);
    page.shapes = diacraft_doc::SharedVec::from_vec(shapes);
}

/// Saves `doc` into `o` and reads the file made again.
fn saved(doc: &Document, o: &Open, what: &str) -> (Vec<u8>, Open) {
    let written = real(doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("{what}: {e}"));
    assert!(written.edited, "{what}: an edit");
    let bytes = written.bytes.clone();
    (written.bytes, open_bytes(bytes))
}

/// The start tag of the `draw:*` element of `content` that has `draw:name="name"`.
fn element_of<'a>(content: &'a str, name: &str) -> &'a str {
    let at = content.find(&format!("draw:name=\"{name}\"")).unwrap_or_else(|| panic!("no element {name}"));
    let from = content[..at].rfind('<').unwrap();
    let to = at + content[at..].find('>').unwrap();
    &content[from..=to]
}

fn attr<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let at = tag.find(&format!(" {name}=\""))? + name.len() + 3;
    Some(&tag[at..at + tag[at..].find('"').unwrap()])
}

/// The `diacraft:id` of the automatic style the shape `name` names, when it names one that has it.
fn stamp_of(content: &str, name: &str) -> Option<u32> {
    let style = attr(element_of(content, name), "draw:style-name")?;
    let at = content.find(&format!("style:name=\"{style}\""))?;
    let body = &content[at..at + content[at..].find("</style:style>").unwrap_or(content.len() - at)];
    let found = body.find(":id=\"")? + 5;
    body[found..found + body[found..].find('"').unwrap()].parse().ok()
}

/// Puts a new shape named `name` into the model with `Ref` naming `target` (when given), under the next `ID` of the file.
fn add(o: &mut Open, name: &str, target: Option<&str>) {
    let id = o.index.next_id(0).unwrap();
    let mut shape = rectangle(id, name, (12.0, 8.0, 3.0, 2.0));
    if let Some(target) = target {
        let to = named(&o.doc, target).id;
        Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new("Ref"), formula(&format!("Sheet.{to}!Width")));
    }
    push_shape(&mut o.doc, shape);
}

/// A page whose fourth shape names its second, and a new shape put first: both named shapes carry `diacraft:id` and the formula resolves after a reopen. The undo (the file's model again, saved
/// into the file) writes no edit.
#[test]
fn a_shape_a_formula_names_keeps_its_id_when_a_shape_is_put_before_it() {
    let mut o = open(&drawing_of(4));
    tie(&mut o.doc, "s4", "s2");
    let (_, o) = saved(&o.doc, &o, "the formula");
    assert_eq!(resolves(&o.doc, "s4"), "s2", "the first save");
    let mut edited = Open { bytes: o.bytes.clone(), doc: o.doc.clone(), index: o.index.clone() };
    add(&mut edited, "new", None);
    last_to_front(&mut edited.doc);
    let (bytes, back) = saved(&edited.doc, &edited, "a shape put first");
    assert_eq!(resolves(&back.doc, "s4"), "s2", "the formula after the reopen");
    let content = part(&bytes, "content.xml");
    assert_eq!(stamp_of(&content, "s2"), Some(named(&edited.doc, "s2").id), "s2 carries its ID: {content}");
    assert_eq!(stamp_of(&content, "s4"), Some(named(&edited.doc, "s4").id), "s4 carries its ID");
    assert_eq!(stamp_of(&content, "s1"), None, "a shape nothing names is not given one");
    // The file read again, saved with no edit, is the same bytes.
    let again = real(&back.doc, &bytes, &back.index).unwrap();
    assert!(!again.edited, "no edit");
    // The undo: the model as it was before the new shape, saved, writes the file's bytes.
    let undone = real(&o.doc, &o.bytes, &o.index).unwrap();
    assert!(!undone.edited && undone.bytes == o.bytes, "the undo writes the file's bytes");
}

/// A shape deleted before a named one, and a reorder, move the places too: the named shape is given its `ID`.
#[test]
fn a_shape_deleted_or_put_elsewhere_before_a_named_one_keeps_the_named_ones_id() {
    for what in ["deleted", "reordered"] {
        let mut o = open(&drawing_of(4));
        tie(&mut o.doc, "s4", "s2");
        let (_, o) = saved(&o.doc, &o, "the formula");
        let mut doc = o.doc.clone();
        let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
        let mut shapes: Vec<Arc<Shape>> = page.shapes.iter().cloned().collect();
        let first = shapes.remove(0);
        if what == "reordered" {
            shapes.insert(2, first);
        }
        page.shapes = diacraft_doc::SharedVec::from_vec(shapes);
        let (bytes, back) = saved(&doc, &o, what);
        assert_eq!(resolves(&back.doc, "s4"), "s2", "{what}");
        assert_eq!(stamp_of(&part(&bytes, "content.xml"), "s2"), Some(named(&doc, "s2").id), "{what}: s2 carries its ID");
    }
}

/// A save that moves no place and names nothing anew gives no shape an `ID`: a delete of the last shape of a page whose fourth names its second.
#[test]
fn a_save_that_moves_no_named_place_gives_no_id() {
    let mut o = open(&drawing_of(5));
    tie(&mut o.doc, "s4", "s2");
    let (_, o) = saved(&o.doc, &o, "the formula");
    let mut doc = o.doc.clone();
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    let mut shapes: Vec<Arc<Shape>> = page.shapes.iter().cloned().collect();
    shapes.pop();
    page.shapes = diacraft_doc::SharedVec::from_vec(shapes);
    let (bytes, back) = saved(&doc, &o, "the last shape deleted");
    assert_eq!(resolves(&back.doc, "s4"), "s2");
    assert_eq!(stamp_of(&part(&bytes, "content.xml"), "s2"), None, "nothing moved, nothing stamped");
}

/// The shape of the case: a formula of a new shape that names a shape of the file saves, the file's shape is given its `ID`, and the formula resolves after a reopen.
#[test]
fn a_formula_of_a_new_shape_that_names_a_shape_of_the_file_is_saved_and_resolves() {
    let mut o = open(&drawing_of(3));
    add(&mut o, "new", Some("s2"));
    let (bytes, back) = saved(&o.doc, &o, "a new shape naming s2");
    assert_eq!(resolves(&back.doc, "new"), "s2");
    let content = part(&bytes, "content.xml");
    assert_eq!(stamp_of(&content, "s2"), Some(named(&o.doc, "s2").id), "{content}");
    assert_eq!(stamp_of(&content, "s1"), None);
    assert_eq!(stamp_of(&content, "s3"), None);
}

/// An automatic style two shapes name is copied before the `ID` is put on it: the other shape's style does not change.
#[test]
fn a_style_two_shapes_name_is_copied_before_the_id_is_put_on_it() {
    let style = r##"<style:style style:name="gr1" style:family="graphic"><style:graphic-properties draw:fill="solid" draw:fill-color="#ff0000"/></style:style>"##;
    let shapes =
        [custom("s1", "1cm"), custom("s2", "6cm")].map(|s| s.replace("<draw:custom-shape ", "<draw:custom-shape draw:style-name=\"gr1\" ")).concat();
    let mut o = open(&Drawing::a4().auto(style).page(&shapes));
    add(&mut o, "new", Some("s2"));
    let (bytes, back) = saved(&o.doc, &o, "a new shape naming s2");
    assert_eq!(resolves(&back.doc, "new"), "s2");
    let content = part(&bytes, "content.xml");
    assert_eq!(attr(element_of(&content, "s1"), "draw:style-name"), Some("gr1"), "s1 keeps its style");
    assert_ne!(attr(element_of(&content, "s2"), "draw:style-name"), Some("gr1"), "s2 has a copy");
    assert_eq!(stamp_of(&content, "s1"), None, "the shared style is not stamped");
    assert_eq!(stamp_of(&content, "s2"), Some(named(&o.doc, "s2").id));
    assert_eq!(
        named(&back.doc, "s1").sheet.cell("FillForegnd").and_then(|c| c.value.as_ref()).map(|v| v.text().to_ascii_uppercase()),
        Some("#FF0000".into())
    );
    assert_eq!(
        named(&back.doc, "s2").sheet.cell("FillForegnd").and_then(|c| c.value.as_ref()).map(|v| v.text().to_ascii_uppercase()),
        Some("#FF0000".into())
    );
}

/// A connector of the file that a new shape's formula names, and a line.
#[test]
fn a_connector_of_the_file_that_a_formula_names_keeps_its_id() {
    let mut o = open(&drawing_of(2));
    let id = o.index.next_id(0).unwrap();
    let mut c = connector(id, (2.0, PAGE_HEIGHT_CM - 4.0, 6.0, PAGE_HEIGHT_CM - 6.0));
    c.name = Some(Arc::from("link"));
    c.name_u = Some(Arc::from("link"));
    push_shape(&mut o.doc, c);
    let (_, o) = saved(&o.doc, &o, "a connector added");
    let mut o = o;
    add(&mut o, "new", Some("link"));
    let (bytes, back) = saved(&o.doc, &o, "a new shape naming the connector");
    assert_eq!(resolves(&back.doc, "new"), "link");
    assert_eq!(stamp_of(&part(&bytes, "content.xml"), "link"), Some(named(&o.doc, "link").id));
}

/// A group of the file takes its `id` in its entry: with a name of its own, and with one two groups share (the entry then has `nth`), put first on the page so that its place moves too.
#[test]
fn a_group_of_the_file_that_a_formula_names_takes_its_id_in_its_entry() {
    let member = |name: &str, x: &str| custom(name, x);
    let group = |name: &str, a: &str, b: &str| format!("<draw:g draw:name=\"{name}\">{}{}</draw:g>", member(a, "1cm"), member(b, "6cm"));
    for (what, first, second) in [("a name of its own", "G", "H"), ("a shared name", "G", "G")] {
        let page = group(first, "a", "b") + &group(second, "c", "d");
        let mut o = open(&Drawing::a4().page(&page));
        let target = all(&o.doc).into_iter().filter(|s| !s.children.is_empty()).nth(1).unwrap().id;
        let id = o.index.next_id(0).unwrap();
        let mut shape = rectangle(id, "new", (12.0, 8.0, 3.0, 2.0));
        Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new("Ref"), formula(&format!("Sheet.{target}!Width")));
        push_shape(&mut o.doc, shape);
        last_to_front(&mut o.doc);
        let (bytes, back) = saved(&o.doc, &o, what);
        let read = named(&back.doc, "new");
        let text = read.sheet.cell("Ref").and_then(|c| c.formula.text()).unwrap();
        assert_eq!(text, format!("Sheet.{target}!Width"), "{what}");
        let groups: Vec<&Shape> = all(&back.doc).into_iter().filter(|s| !s.children.is_empty()).collect();
        let found = groups
            .iter()
            .find(|s| s.id == target)
            .unwrap_or_else(|| panic!("{what}: no group with the ID {target}: {:?}", groups.iter().map(|g| g.id).collect::<Vec<_>>()));
        assert_eq!(found.children.iter().filter_map(|c| c.name.as_deref()).collect::<Vec<_>>(), ["c", "d"], "{what}: the second group");
        let again = real(&back.doc, &bytes, &back.index).unwrap();
        assert!(!again.edited, "{what}: a save with no edit");
    }
}

/// A flat drawing keeps the `ID` on the shape's style; a group of one has no entry to keep it in and is refused in words that say why.
#[test]
fn a_flat_drawing_keeps_the_id_of_a_shape_and_says_why_it_cannot_keep_a_groups() {
    let o = open_bytes(Flat::of(&drawing_of(3)).bytes());
    let mut o = o;
    add(&mut o, "new", Some("s2"));
    let written = save(&o.doc, &o.bytes, &o.index).unwrap();
    let back = open_bytes(written.bytes);
    assert_eq!(resolves(&back.doc, "new"), "s2", "flat");

    let page = format!("<draw:g draw:name=\"G\">{}{}</draw:g>", custom("a", "1cm"), custom("b", "6cm"));
    let mut o = open_bytes(Flat::of(&Drawing::a4().page(&page)).bytes());
    let target = all(&o.doc).first().unwrap().id;
    let id = o.index.next_id(0).unwrap();
    let mut shape = rectangle(id, "new", (12.0, 8.0, 3.0, 2.0));
    Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new("Ref"), formula(&format!("Sheet.{target}!Width")));
    push_shape(&mut o.doc, shape);
    match save(&o.doc, &o.bytes, &o.index) {
        Err(WriteError::Unsupported(words)) => assert!(words.contains("group") && words.contains("flat"), "{words}"),
        other => panic!("a group of a flat drawing that a formula names: {:?}", other.map(|w| w.edited)),
    }
}

/// A new connector glued to a shape of the file gives the shape no number when no place moves (the file's own glue names it by its element), and a connection row that names a shape whose place
/// the save moves gives it its `ID`: a shape taken away before it.
#[test]
fn a_connection_row_that_names_a_shape_of_the_file_gives_it_its_id_only_when_the_save_moves_its_place() {
    for (moves, want) in [(false, None), (true, Some(3))] {
        let mut o = open(&drawing_of(3));
        let id = o.index.next_id(0).unwrap();
        push_shape(&mut o.doc, connector(id, (2.0, PAGE_HEIGHT_CM - 4.0, 6.0, PAGE_HEIGHT_CM - 6.0)));
        let to = named(&o.doc, "s3").id;
        glue_part(&mut o.doc, id, true, to, 3);
        if moves {
            let page = Arc::make_mut(o.doc.pages.get_mut(0).unwrap());
            let rest: Vec<Arc<Shape>> = page.shapes.iter().skip(1).cloned().collect();
            page.shapes = diacraft_doc::SharedVec::from_vec(rest);
        }
        let (bytes, back) = saved(&o.doc, &o, "a glued connector");
        assert_eq!(back.doc.pages.get(0).unwrap().connects.iter().count(), 1, "moves {moves}");
        let content = part(&bytes, "content.xml");
        assert_eq!(stamp_of(&content, "s3"), want.map(|_| to), "moves {moves}: {content}");
        assert_eq!(stamp_of(&content, "s2"), None, "moves {moves}");
        // The connector reads back glued to s3, whatever its number is.
        let glued = back.doc.pages.get(0).unwrap().connects.iter().next().map(|c| c.to_sheet).unwrap();
        assert_eq!(all(&back.doc).into_iter().find(|s| s.id == glued).and_then(|s| s.name.as_deref()), Some("s3"), "moves {moves}");
    }
}

/// A formula that names a shape the page does not hold names none after a reopen either: the shapes behind the one taken away do not take its number.
#[test]
fn a_formula_that_names_a_shape_taken_away_names_no_other_after_a_reopen() {
    let mut o = open(&drawing_of(4));
    tie(&mut o.doc, "s4", "s1");
    let (_, o) = saved(&o.doc, &o, "the formula");
    let mut doc = o.doc.clone();
    let gone = named(&doc, "s1").id;
    Arc::make_mut(doc.pages.get_mut(0).unwrap()).shapes.remove(0);
    let (bytes, back) = saved(&doc, &o, "the shape taken away");
    assert!(all(&back.doc).iter().all(|shape| shape.id != gone), "a shape took the number {gone}");
    let formula = named(&back.doc, "s4").sheet.cell("Ref").and_then(|cell| cell.formula.text().map(str::to_owned));
    assert_eq!(formula, Some(format!("Sheet.{gone}!Width")));
    assert!(!real(&back.doc, &bytes, &back.index).unwrap().edited, "no edit");
}
