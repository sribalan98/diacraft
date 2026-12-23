//! **A group that is turned or flipped is written**. A `draw:g` has no frame, angle or pin of its own, so each member is written at its
//! pose on the page (page flips the product of the flips of the shape and of every group round it, page turn what is left), a group's face at the group's page pose, and the group's page turn and flips in its entry
//! of DiaCraft's document file as `turn="a fx fy"` beside `box` and `frame`. The reader reads such a group in the axes of that turn. The vectors are.
//!
//! **What is asserted is the standard markup** (attributes, mirrors, transform, text areas) and DiaCraft's reading of it, not DiaCraft's carried data alone. `ODGFLIP_OUT` names a folder into which the vectors'
//! files are written, for a look by LibreOffice (headless).

use std::f64::consts::FRAC_PI_2;
use std::sync::Arc;

use diacraft_doc::{CellName, Document, Row, Section, Shape, ShapeList, ShapeType, Text, TextPart};
use diacraft_odg::{Limits, ReadReport, WriteOptions, Written, read, write_with};

use crate::ext::carry::repack;
use crate::package::flat::Flat;
use crate::package::flat_write::{picture_shape, small_png};
use crate::support::drawing::Drawing;
use crate::write::plan::write_core::{Open, custom, open, open_bytes, part, real, set_num};
use crate::write::shapes::write_groups::{cell, unkept};
use crate::write::shapes::write_new::{connector, glue_part, push_shape, rectangle};

/// A Letter page, 8.5 by 11 inches, with the one custom shape `s1`.
fn letter() -> Drawing {
    let mut d = Drawing::a4();
    d.styles_auto = d
        .styles_auto
        .replace(r#"fo:page-width="21cm""#, r#"fo:page-width="8.5in""#)
        .replace(r#"fo:page-height="29.7cm""#, r#"fo:page-height="11in""#);
    d.page(&custom("s1", "1cm"))
}

/// A rectangle `w` by `h` inches with its pin at (`px`, `py`) inches of its parent's frame and its local pin at the middle.
fn rect_in(id: u32, name: &str, (w, h): (f64, f64), (px, py): (f64, f64)) -> Shape {
    let mut shape = rectangle(id, name, (0.0, 0.0, w * 2.54, h * 2.54));
    set_num(&mut shape, "PinX", px);
    set_num(&mut shape, "PinY", py);
    shape
}

/// [`rect_in`] whose outline is a right triangle with its right angle at its lower-left corner.
fn right_triangle(id: u32, name: &str, size: (f64, f64), pin: (f64, f64)) -> Shape {
    let mut shape = rect_in(id, name, size, pin);
    let sheet = Arc::make_mut(&mut shape.sheet);
    let (w, h) = size;
    let mut geometry = Section::new("Geometry", Some(0));
    for (i, (kind, fx, x, fy, y)) in [
        ("MoveTo", None, 0.0, None, 0.0),
        ("LineTo", Some("Width"), w, None, 0.0),
        ("LineTo", None, 0.0, Some("Height"), h),
        ("LineTo", None, 0.0, None, 0.0),
    ]
    .into_iter()
    .enumerate()
    {
        let mut row = Row { row_type: Some(Arc::from(kind)), ix: Some(i as u32 + 1), ..Row::default() };
        row.cells.insert(CellName::new("X"), cell(fx, x));
        row.cells.insert(CellName::new("Y"), cell(fy, y));
        geometry.rows.push(Arc::new(row));
    }
    sheet.sections.retain(|s| s.name.as_str() != "Geometry");
    sheet.sections.push(Arc::new(geometry));
    shape
}

/// A group called `name`, `w` by `h` inches with its pin at (`px`, `py`) of its parent's frame, its local pin at the middle, holding `members`.
fn group_in(id: u32, name: &str, (w, h): (f64, f64), (px, py): (f64, f64), members: Vec<Shape>) -> Shape {
    let mut shape = Shape::new(id);
    shape.kind = ShapeType::Group;
    if !name.is_empty() {
        shape.name = Some(Arc::from(name));
        shape.name_u = Some(Arc::from(name));
    }
    let sheet = Arc::make_mut(&mut shape.sheet);
    for (n, f, v) in [
        ("PinX", None, px),
        ("PinY", None, py),
        ("Width", None, w),
        ("Height", None, h),
        ("LocPinX", Some("Width*0.5"), w / 2.0),
        ("LocPinY", Some("Height*0.5"), h / 2.0),
    ] {
        sheet.cells.insert(CellName::new(n), cell(f, v));
    }
    shape.children = ShapeList::from_vec(members.into_iter().map(Arc::new).collect());
    shape
}

fn put(shape: &mut Shape, name: &str, value: f64) {
    Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new(name), cell(None, value));
}

/// The words `WORD` on the group, in a block the upper half of the frame.
fn words_upper_half(shape: &mut Shape, (w, h): (f64, f64)) {
    shape.text = Some(Arc::new(Text { parts: vec![TextPart::Chars(Arc::from("WORD"))], ..Text::default() }));
    let sheet = Arc::make_mut(&mut shape.sheet);
    for (n, f, v) in [
        ("TxtPinX", Some("Width*0.5"), w / 2.0),
        ("TxtPinY", Some("Height*0.75"), h * 0.75),
        ("TxtWidth", Some("Width"), w),
        ("TxtHeight", Some("Height*0.5"), h * 0.5),
    ] {
        sheet.cells.insert(CellName::new(n), cell(f, v));
    }
}

/// The group: `G` flipped on its y axis with the triangle `T` and a text in its upper half; `more` members are put beside `T`.
fn v118_group(first: u32, more: Vec<Shape>) -> Shape {
    let mut members = vec![right_triangle(first, "T", (2.0, 1.0), (1.0, 1.5))];
    members.extend(more);
    let mut g = group_in(first + 10, "G", (2.0, 2.0), (5.5, 5.0), members);
    put(&mut g, "FlipY", 1.0);
    words_upper_half(&mut g, (2.0, 2.0));
    g
}

/// The group: `H` turned a quarter turn with the rectangle `R` and the small right triangle `S`.
fn v119_group(first: u32) -> Shape {
    let members = vec![rect_in(first, "R", (3.0, 1.0), (1.5, 0.5)), right_triangle(first + 1, "S", (0.5, 0.5), (0.25, 0.75))];
    let mut h = group_in(first + 2, "H", (3.0, 1.0), (4.25, 4.0), members);
    put(&mut h, "Angle", FRAC_PI_2);
    h
}

/// The groups: `O` flipped on its y axis holding `I` flipped on its x axis (which holds the triangle `M`) and the rectangle `N`.
fn v120_group(first: u32) -> Shape {
    let m = right_triangle(first, "M", (1.0, 1.0), (0.5, 0.5));
    let mut i = group_in(first + 1, "I", (1.0, 1.0), (0.5, 1.5), vec![m]);
    put(&mut i, "FlipX", 1.0);
    let n = rect_in(first + 2, "N", (1.0, 1.0), (1.5, 0.5));
    let mut o = group_in(first + 3, "O", (2.0, 2.0), (4.0, 4.0), vec![i, n]);
    put(&mut o, "FlipY", 1.0);
    o
}

/// The drawing with `build`'s shape added after `s1` and saved, and the group's ids.
fn saved(build: impl FnOnce(u32) -> Shape) -> (Open, Written) {
    let mut o = open(&letter());
    let first = o.index.next_id(0).unwrap();
    push_shape(&mut o.doc, build(first));
    let written = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("not saved: {e}"));
    (o, written)
}

/// The group at the page's second place (after `s1`).
fn group_of(doc: &Document) -> &Shape {
    doc.pages.get(0).unwrap().shapes.get(1).expect("the group")
}

fn at<'a>(shape: &'a Shape, path: &[usize]) -> &'a Shape {
    path.iter().fold(shape, |s, i| s.children.get(*i).unwrap_or_else(|| panic!("no member {i} of {:?}", s.name)))
}

/// The number the cell holds, 0 for one the shape does not have (a frame's turn and flips are there only when they are not 0).
fn n(shape: &Shape, name: &str) -> f64 {
    shape.sheet.cell(name).and_then(|c| c.value.as_ref()?.number()).unwrap_or(0.0)
}

#[track_caller]
fn near(what: &str, got: f64, want: f64) {
    assert!((got - want).abs() < 1e-6, "{what}: {got} against {want}");
}

#[track_caller]
fn assert_frame(what: &str, s: &Shape, pin: (f64, f64), size: (f64, f64), angle: f64, flips: (f64, f64)) {
    near(&format!("{what} PinX"), n(s, "PinX"), pin.0);
    near(&format!("{what} PinY"), n(s, "PinY"), pin.1);
    near(&format!("{what} Width"), n(s, "Width"), size.0);
    near(&format!("{what} Height"), n(s, "Height"), size.1);
    assert!((n(s, "Angle") - angle).abs() < 1e-9, "{what} Angle: {} against {angle}", n(s, "Angle"));
    assert_eq!((n(s, "FlipX"), n(s, "FlipY")), flips, "{what} flips");
}

/// The text of the elements of the `k`-th `draw:g` of the page (0 the first in document order), the group's start tag and its content to its end.
fn g_of(content: &str, k: usize) -> String {
    let starts: Vec<usize> =
        content.match_indices("<draw:g").filter(|(i, _)| matches!(content[*i + 7..].chars().next(), Some(' ' | '>'))).map(|(i, _)| i).collect();
    let from = *starts.get(k).unwrap_or_else(|| panic!("no draw:g {k}: {content}"));
    let mut depth = 0i32;
    let mut at = from;
    loop {
        let rest = &content[at..];
        let open = rest.match_indices("<draw:g").find(|(i, _)| matches!(rest[*i + 7..].chars().next(), Some(' ' | '>'))).map(|(i, _)| i);
        let close = rest.find("</draw:g>").unwrap_or_else(|| panic!("a draw:g with no end"));
        match open {
            Some(o) if o < close => {
                depth += 1;
                at += o + 7;
            }
            _ => {
                depth -= 1;
                at += close + 9;
                if depth == 0 {
                    return content[from..at].to_owned();
                }
            }
        }
    }
}

/// The custom shapes of the text `inside`, each as its whole element, in document order.
fn customs(inside: &str) -> Vec<String> {
    inside.split("<draw:custom-shape").skip(1).map(|t| t.split("</draw:custom-shape>").next().unwrap().to_owned()).collect()
}

/// The value of the attribute `name` (with its prefix) in `element`.
fn attr(element: &str, name: &str) -> Option<String> {
    let key = format!(" {name}=\"");
    let from = element.find(&key)? + key.len();
    let to = element[from..].find('"')? + from;
    Some(element[from..to].to_owned())
}

#[track_caller]
fn assert_attr(element: &str, name: &str, want: Option<&str>) {
    assert_eq!(attr(element, name).as_deref(), want, "{name} of {element}");
}

/// The group entry named `name` of the document file, as its start tag's text.
fn entry(bytes: &[u8], name: &str) -> String {
    let file = part(bytes, "DiaCraft/document.xml");
    file.split('<')
        .find(|t| t.contains("group ") && t.contains(&format!(" name=\"{name}\"")))
        .unwrap_or_else(|| panic!("no group entry {name}: {file}"))
        .to_owned()
}

fn reread(written: &Written) -> (Open, ReadReport) {
    let (doc, report) = read(&written.bytes, &Limits::default()).unwrap_or_else(|e| panic!("did not read: {e}"));
    (Open { bytes: written.bytes.clone(), doc, index: report.index.clone() }, report)
}

fn read_report(bytes: &[u8]) -> ReadReport {
    read(bytes, &Limits::default()).unwrap().1
}

/// A copy of the file for a look by another program, when `ODGFLIP_OUT` names a folder.
fn keep_for_a_look(name: &str, bytes: &[u8]) {
    if let Ok(folder) = std::env::var("ODGFLIP_OUT") {
        std::fs::write(std::path::Path::new(&folder).join(name), bytes).unwrap();
    }
}

/// A save of what was read changes nothing and writes the file's bytes.
#[track_caller]
fn assert_no_edit(what: &str, o: &Open) {
    let again = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("{what}: not saved again: {e}"));
    assert!(!again.edited && again.bytes == o.bytes, "{what}: a save of what was read is an edit");
}

// ------------------------------------------------------------------------------------------------------------------------------ V118

#[test]
fn v118_a_flipped_group_with_text_writes_its_member_and_face_mirrored_and_its_turn_in_its_entry() {
    let (_, written) = saved(|first| v118_group(first, Vec::new()));
    keep_for_a_look("v118.odg", &written.bytes);
    assert_eq!(written.notes, [], "the frame is kept");
    let content = part(&written.bytes, "content.xml");
    let g = g_of(&content, 0);
    let shapes = customs(&g);
    assert_eq!(shapes.len(), 2, "T and the face: {g}");
    let (t, face) = (&shapes[0], &shapes[1]);
    assert_attr(t, "svg:x", Some("4.5in"));
    assert_attr(t, "svg:y", Some("6in"));
    assert_attr(t, "draw:mirror-vertical", Some("true"));
    assert_attr(t, "draw:mirror-horizontal", None);
    assert_attr(t, "draw:text-rotate-angle", Some("180"));
    assert_attr(t, "draw:transform", None);
    assert_attr(face, "svg:width", Some("2in"));
    assert_attr(face, "svg:height", Some("2in"));
    assert_attr(face, "svg:x", Some("4.5in"));
    assert_attr(face, "svg:y", Some("5in"));
    assert_attr(face, "draw:mirror-vertical", Some("true"));
    assert_attr(face, "draw:text-rotate-angle", Some("180"));
    assert_attr(face, "draw:text-areas", Some("0 0 21600 10800"));
    assert!(face.contains("WORD"), "{face}");
    let entry = entry(&written.bytes, "G");
    assert_attr(&entry, "turn", Some("0 0 1"));
    assert_attr(&entry, "box", Some("0 1 2 2"));
    assert_attr(&entry, "frame", Some("2 2 1 1"));
    // The turn is in the entry's attribute alone, and no cell of the entry's sheet (so the group is not turned twice).
    assert!(!part(&written.bytes, "DiaCraft/document.xml").contains("N=\"FlipY\""), "{}", part(&written.bytes, "DiaCraft/document.xml"));
    let (back, report) = reread(&written);
    assert!(report.warnings.is_empty(), "{:?}", report.warnings);
    let g = group_of(&back.doc);
    assert_frame("G", g, (5.5, 5.0), (2.0, 2.0), 0.0, (0.0, 1.0));
    assert_eq!(g.children.len(), 1, "the face is no shape of the model");
    assert_frame("T", at(g, &[0]), (1.0, 1.5), (2.0, 1.0), 0.0, (0.0, 0.0));
    for (name, want) in [("TxtPinY", 1.5), ("TxtHeight", 1.0), ("TxtPinX", 1.0), ("TxtWidth", 2.0), ("TxtAngle", 0.0)] {
        near(name, n(g, name), want);
    }
    assert!(format!("{:?}", g.text).contains("WORD"));
    assert_no_edit("V118", &back);
}

// ------------------------------------------------------------------------------------------------------------------------------ V119

#[test]
fn v119_a_turned_group_writes_its_members_turned_and_reads_back_turned() {
    let (_, written) = saved(v119_group);
    keep_for_a_look("v119.odg", &written.bytes);
    assert_eq!(written.notes, []);
    let content = part(&written.bytes, "content.xml");
    let shapes = customs(&g_of(&content, 0));
    assert_eq!(shapes.len(), 2, "no face: {content}");
    for s in &shapes {
        let transform = attr(s, "draw:transform").unwrap_or_default();
        assert!(transform.starts_with("rotate (1.5707963267948966)"), "{transform}");
        assert_attr(s, "draw:mirror-vertical", None);
        assert_attr(s, "draw:mirror-horizontal", None);
    }
    assert!(!content.contains("<draw:g draw:transform"), "the group gets no attribute for the turn");
    let e = entry(&written.bytes, "H");
    assert_attr(&e, "turn", Some("1.5707963267948966 0 0"));
    assert_attr(&e, "box", Some("0 0 3 1"));
    assert_attr(&e, "frame", Some("3 1 1.5 0.5"));
    let (back, report) = reread(&written);
    assert!(report.warnings.is_empty(), "{:?}", report.warnings);
    let h = group_of(&back.doc);
    assert_frame("H", h, (4.25, 4.0), (3.0, 1.0), FRAC_PI_2, (0.0, 0.0));
    assert_frame("R", at(h, &[0]), (1.5, 0.5), (3.0, 1.0), 0.0, (0.0, 0.0));
    assert_frame("S", at(h, &[1]), (0.25, 0.75), (0.5, 0.5), 0.0, (0.0, 0.0));
    assert!(at(h, &[0]).sheet.cell("Angle").is_none() && at(h, &[1]).sheet.cell("Angle").is_none(), "no turn of the member's own");
    assert_no_edit("V119", &back);
    // Without DiaCraft's document file the group is the upright box of its members, which keep the turn the page shows.
    let bare = crate::ext::carry::repack(&written.bytes, "DiaCraft/document.xml", |_| "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<x/>".to_owned());
    let upright = open_bytes(bare);
    let h = group_of(&upright.doc);
    assert_frame("H without the file", h, (4.25, 4.0), (1.0, 3.0), 0.0, (0.0, 0.0));
    for i in 0..2 {
        assert!((n(at(h, &[i]), "Angle") - FRAC_PI_2).abs() < 1e-9, "member {i}");
    }
}

// ------------------------------------------------------------------------------------------------------------------------------ V120

#[test]
fn v120_nested_flips_compose_into_page_flips_and_each_group_keeps_its_own() {
    let (_, written) = saved(v120_group);
    keep_for_a_look("v120.odg", &written.bytes);
    assert_eq!(written.notes, []);
    let content = part(&written.bytes, "content.xml");
    let outer = g_of(&content, 0);
    let shapes = customs(&outer);
    assert_eq!(shapes.len(), 2, "{outer}");
    let (m, nn) = (&shapes[0], &shapes[1]);
    // M: both mirrors (page flips (1, 1)), never a half turn, its centre at (3.5, 3.5) in, its frame 1 by 1 at (3, 7) from the page's top.
    assert_attr(m, "draw:mirror-horizontal", Some("true"));
    assert_attr(m, "draw:mirror-vertical", Some("true"));
    assert_attr(m, "draw:transform", None);
    assert_attr(m, "svg:x", Some("3in"));
    assert_attr(m, "svg:y", Some("7in"));
    assert_attr(nn, "draw:mirror-vertical", Some("true"));
    assert_attr(nn, "draw:mirror-horizontal", None);
    assert_attr(nn, "svg:x", Some("4in"));
    assert_attr(nn, "svg:y", Some("6in"));
    let i = entry(&written.bytes, "I");
    assert_attr(&i, "turn", Some("0 1 1"));
    assert_attr(&i, "box", Some("0 0 1 1"));
    assert_attr(&i, "frame", Some("1 1 0.5 0.5"));
    let o = entry(&written.bytes, "O");
    assert_attr(&o, "turn", Some("0 0 1"));
    assert_attr(&o, "box", Some("0 0 2 2"));
    assert_attr(&o, "frame", Some("2 2 1 1"));
    let (back, report) = reread(&written);
    assert!(report.warnings.is_empty(), "{:?}", report.warnings);
    let o = group_of(&back.doc);
    assert_frame("O", o, (4.0, 4.0), (2.0, 2.0), 0.0, (0.0, 1.0));
    assert_frame("I", at(o, &[0]), (0.5, 1.5), (1.0, 1.0), 0.0, (1.0, 0.0));
    assert_frame("M", at(o, &[0, 0]), (0.5, 0.5), (1.0, 1.0), 0.0, (0.0, 0.0));
    assert_frame("N", at(o, &[1]), (1.5, 0.5), (1.0, 1.0), 0.0, (0.0, 0.0));
    assert_no_edit("V120", &back);
}

// ------------------------------------------------------------------------------------------------------------------------------ V121

#[test]
fn v121_what_was_read_saves_as_no_edit() {
    for (what, build) in [
        ("V118", Box::new(|f| v118_group(f, Vec::new())) as Box<dyn Fn(u32) -> Shape>),
        ("V119", Box::new(v119_group)),
        ("V120", Box::new(v120_group)),
    ] {
        let (_, written) = saved(build);
        let (back, _) = reread(&written);
        assert_no_edit(what, &back);
    }
}

#[test]
fn v121_a_moved_flipped_group_keeps_its_entry_and_reads_back_moved() {
    let (_, written) = saved(|first| v118_group(first, Vec::new()));
    let (mut back, _) = reread(&written);
    let id = group_of(&back.doc).id;
    set_num(crate::write::plan::write_core::shape_mut(&mut back.doc, 0, id), "PinX", 6.5);
    let moved = real(&back.doc, &back.bytes, &back.index).unwrap_or_else(|e| panic!("not saved: {e}"));
    assert_eq!(moved.notes, []);
    let shapes = customs(&g_of(&part(&moved.bytes, "content.xml"), 0));
    assert_attr(&shapes[0], "svg:x", Some("5.5in"));
    assert_attr(&shapes[0], "draw:mirror-vertical", Some("true"));
    assert_attr(&shapes[1], "svg:x", Some("5.5in"));
    let e = entry(&moved.bytes, "G");
    assert_attr(&e, "turn", Some("0 0 1"));
    assert_attr(&e, "box", Some("0 1 2 2"));
    assert_attr(&e, "frame", Some("2 2 1 1"));
    let (again, report) = reread(&moved);
    assert!(report.warnings.is_empty(), "{:?}", report.warnings);
    assert_frame("G", group_of(&again.doc), (6.5, 5.0), (2.0, 2.0), 0.0, (0.0, 1.0));
    assert_no_edit("the moved group", &again);
}

#[test]
fn v121_a_turn_of_a_group_of_the_file_is_written_there() {
    let (_, written) = saved(v119_group);
    let (mut back, _) = reread(&written);
    let id = group_of(&back.doc).id;
    let h = crate::write::plan::write_core::shape_mut(&mut back.doc, 0, id);
    set_num(h, "Angle", 120f64.to_radians());
    let turned = real(&back.doc, &back.bytes, &back.index).unwrap_or_else(|e| panic!("not saved: {e}"));
    assert_eq!(turned.notes, []);
    for s in customs(&g_of(&part(&turned.bytes, "content.xml"), 0)) {
        let transform = attr(&s, "draw:transform").unwrap_or_default();
        let angle: f64 = transform.split(['(', ')']).nth(1).unwrap().parse().unwrap();
        assert!((angle - 120f64.to_radians()).abs() < 1e-9, "{transform}");
    }
    let e = entry(&turned.bytes, "H");
    let turn = attr(&e, "turn").unwrap();
    let angle: f64 = turn.split(' ').next().unwrap().parse().unwrap();
    assert!((angle - 2.0943951023931953).abs() < 1e-12, "{turn}");
    let (again, report) = reread(&turned);
    assert!(report.warnings.is_empty(), "{:?}", report.warnings);
    let h = group_of(&again.doc);
    assert_frame("H", h, (4.25, 4.0), (3.0, 1.0), 120f64.to_radians(), (0.0, 0.0));
    assert_frame("R", at(h, &[0]), (1.5, 0.5), (3.0, 1.0), 0.0, (0.0, 0.0));
    assert_no_edit("the turned group", &again);
}

#[test]
fn v121_a_flip_back_of_a_group_of_the_file_is_written_by_both_paths() {
    let (_, written) = saved(|first| v118_group(first, Vec::new()));
    let (back, _) = reread(&written);
    let mut doc = back.doc.clone();
    let id = group_of(&doc).id;
    set_num(crate::write::plan::write_core::shape_mut(&mut doc, 0, id), "FlipY", 0.0);
    // The save into the file: T without its mirror, the face unflipped and the entry with no `turn`.
    let spliced = real(&doc, &back.bytes, &back.index).unwrap_or_else(|e| panic!("not written: {e}"));
    // The model path (the drawing saved as another drawing) writes the same markup.
    let other = write_with(&doc, None, &WriteOptions::default()).unwrap_or_else(|e| panic!("not written: {e}"));
    for (what, bytes) in [("splice", &spliced.bytes), ("model", &other.bytes)] {
        let content = part(bytes, "content.xml");
        let shapes = customs(&g_of(&content, 0));
        for shape in &shapes {
            assert!(attr(shape, "draw:mirror-vertical").is_none_or(|v| v == "false"), "{what}: no mirror: {shape}");
        }
        let again = open_bytes(bytes.clone());
        assert_frame("G", group_of(&again.doc), (5.5, 5.0), (2.0, 2.0), 0.0, (0.0, 0.0));
        let entry = part(bytes, "DiaCraft/document.xml");
        assert!(!entry.contains(" turn=\""), "{what}: no turn: {entry}");
    }
    // The undo saves as no edit.
    assert_no_edit("the undo", &back);
}

// ------------------------------------------------------------------------------------------------------------------------------ V122

#[test]
fn v122_connectors_glued_between_members_of_a_flipped_group_use_the_page_flips() {
    let mut o = open(&letter());
    let first = o.index.next_id(0).unwrap();
    let b = rect_in(first + 1, "B", (0.5, 0.5), (0.25, 0.25));
    let mut group = v118_group(first, vec![b]);
    // A connector of the group from T's right middle (row 3), at (2, 1.5) of the group, to B's top middle (row 0), at (0.25, 0.5). (The helper takes centimetres.)
    let c = connector(first + 2, (2.0 * 2.54, 1.5 * 2.54, 0.25 * 2.54, 0.5 * 2.54));
    let mut members: Vec<Arc<Shape>> = group.children.iter().cloned().collect();
    members.push(Arc::new(c));
    group.children = ShapeList::from_vec(members);
    push_shape(&mut o.doc, group);
    glue_part(&mut o.doc, first + 2, true, first, 103);
    glue_part(&mut o.doc, first + 2, false, first + 1, 100);
    let written = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("not saved: {e}"));
    let content = part(&written.bytes, "content.xml");
    let tag = content.split("<draw:connector").nth(1).unwrap_or_else(|| panic!("{content}")).split('>').next().unwrap().to_owned();
    // Beside exactly one flip (both targets' page flips are (0, 1)) the side points keep their numbers: the right middle is 3, the top is 0.
    assert_attr(&tag, "draw:start-glue-point", Some("3"));
    assert_attr(&tag, "draw:end-glue-point", Some("0"));
    // The ends are on the page where the session has them: T's right middle mirrored is at (6.5, 4.5) up, so 6.5 in from the left and 6.5 in from the top.
    assert_attr(&tag, "svg:x1", Some("6.5in"));
    assert_attr(&tag, "svg:y1", Some("6.5in"));
    let (back, report) = reread(&written);
    assert!(report.warnings.is_empty(), "{:?}", report.warnings);
    let page = back.doc.pages.get(0).unwrap();
    let rows: Vec<(u32, Option<u32>)> = page.connects.iter().map(|c| (c.to_sheet, c.to_part)).collect();
    let g = group_of(&back.doc);
    assert!(rows.contains(&(at(g, &[0]).id, Some(103))) && rows.contains(&(at(g, &[1]).id, Some(100))), "{rows:?}");
    let line = at(g, &[2]);
    for (name, want) in [("BeginX", 2.0), ("BeginY", 1.5), ("EndX", 0.25), ("EndY", 0.5)] {
        near(name, n(line, name), want);
    }
    assert_no_edit("V122", &back);
}

#[test]
fn v122_a_connector_glued_to_the_flipped_group_itself_is_written_and_reads_back_glued_to_it() {
    let mut o = open(&letter());
    let first = o.index.next_id(0).unwrap();
    let g = v118_group(first, Vec::new());
    let gid = g.id;
    push_shape(&mut o.doc, g);
    // A connector outside the group to its top connection point (row 0): the frame's top middle, mirrored down by the flip.
    let c = connector(first + 20, (3.0 * 2.54, 3.0 * 2.54, 5.5 * 2.54, 4.0 * 2.54));
    push_shape(&mut o.doc, c);
    glue_part(&mut o.doc, first + 20, false, gid, 100);
    let written = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("not saved: {e}"));
    assert_eq!(written.notes, [], "The turn is kept in the entry, glued or not");
    assert_attr(&entry(&written.bytes, "G"), "turn", Some("0 0 1"));
    let (back, report) = reread(&written);
    assert!(report.warnings.is_empty(), "{:?}", report.warnings);
    let page = back.doc.pages.get(0).unwrap();
    let g = group_of(&back.doc);
    assert!(page.connects.iter().any(|c| c.to_sheet == g.id && c.to_part == Some(100)), "{:?}", page.connects);
    assert_frame("G", g, (5.5, 5.0), (2.0, 2.0), 0.0, (0.0, 1.0));
}

// ------------------------------------------------------------------------------------------------------------------------------ V123

/// A flat drawing of a Letter page with `build`'s shape added, saved.
fn flat_saved(build: impl FnOnce(u32) -> Shape) -> Written {
    let flat = Flat::of(&letter());
    let mut o = open_bytes(flat.bytes());
    let first = o.index.next_id(0).unwrap();
    push_shape(&mut o.doc, build(first));
    real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("not saved: {e}"))
}

/// A turn in a flat `.fodg` rides on the group's own automatic style with its `box` and `frame`, so there is no note and the group
/// reads back turned as V119 reads it.
#[test]
fn v123_a_turn_in_a_flat_file_rides_on_the_groups_own_style_and_reads_back_turned() {
    let written = flat_saved(v119_group);
    assert_eq!(written.notes, [], "{:?}", written.notes);
    let text = String::from_utf8(written.bytes.clone()).unwrap();
    for attribute in [" diacraft:turn=\"1.5707963267948966 0 0\"", " diacraft:box=\"0 0 3 1\"", " diacraft:frame=\"3 1 1.5 0.5\""] {
        assert!(text.contains(attribute), "{attribute}: {text}");
    }
    let back = open_bytes(written.bytes.clone());
    let h = group_of(&back.doc);
    assert_frame("H flat", h, (4.25, 4.0), (3.0, 1.0), FRAC_PI_2, (0.0, 0.0));
    assert_frame("S flat", at(h, &[1]), (0.25, 0.75), (0.5, 0.5), 0.0, (0.0, 0.0));
}

#[test]
fn v123_a_faced_flipped_group_of_a_flat_file_keeps_its_pose_by_its_face() {
    let written = flat_saved(|first| v118_group(first, Vec::new()));
    assert_eq!(written.notes, [], "the face carries the pose");
    let back = open_bytes(written.bytes.clone());
    let g = group_of(&back.doc);
    assert_frame("G flat", g, (5.5, 5.0), (2.0, 2.0), 0.0, (0.0, 1.0));
    assert_frame("T flat", at(g, &[0]), (1.0, 1.5), (2.0, 1.0), 0.0, (0.0, 0.0));
}

/// The third case (an entry keyed by place, and no name added): an unnamed turned group in an unnamed group keeps its turn in its entry, and says nothing.
#[test]
fn v123_an_unnamed_turned_group_inside_an_unnamed_group_keeps_its_turn_in_an_entry_keyed_by_its_place() {
    let mut o = open(&letter());
    let first = o.index.next_id(0).unwrap();
    let mut inner = group_in(first + 1, "", (3.0, 1.0), (1.5, 0.5), vec![rect_in(first, "R", (3.0, 1.0), (1.5, 0.5))]);
    put(&mut inner, "Angle", 0.5);
    push_shape(&mut o.doc, group_in(first + 2, "", (3.0, 1.0), (4.0, 4.0), vec![inner]));
    let written = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("not saved: {e}"));
    assert_eq!(unkept(&written.notes), [], "{:?}", written.notes);
    assert!(part(&written.bytes, "content.xml").contains("rotate (0.5)"));
    assert!(part(&written.bytes, "DiaCraft/document.xml").contains(" turn=\""), "the turn rides in the entry");
    let back = open_bytes(written.bytes.clone());
    let outer = back.doc.pages.get(0).unwrap().shapes.get(1).unwrap();
    let inner = outer.children.get(0).unwrap();
    assert!((n(inner, "Angle") - 0.5).abs() < 1e-9, "the inner group reads back turned: {}", n(inner, "Angle"));
    assert_eq!(n(outer, "Angle"), 0.0, "the outer group holds no turn: {}", n(outer, "Angle"));
}

// ------------------------------------------------------------------------------------------------------------------------------ V125

// ------------------------------------------------------------------------------------------------------------------------------ ownership V119

#[test]
fn ownership_v119_the_turn_text_the_warnings_of_a_bad_one_and_the_drift_that_is_no_edit() {
    let (_, written) = saved(v119_group);
    let (back, _) = reread(&written);
    let again = real(&back.doc, &back.bytes, &back.index).unwrap();
    let e = entry(&again.bytes, "H");
    assert_attr(&e, "turn", Some("1.5707963267948966 0 0"));
    assert_attr(&e, "box", Some("0 0 3 1"));
    assert_attr(&e, "frame", Some("3 1 1.5 0.5"));
    let good = " turn=\"1.5707963267948966 0 0\"";
    for (what, change) in [
        (
            "a flip that is neither 0 nor 1",
            Box::new(|t: String| t.replace(good, " turn=\"1.5707963267948966 0 2\"")) as Box<dyn Fn(String) -> String>,
        ),
        ("an angle that is no number", Box::new(|t: String| t.replace(good, " turn=\"x 0 0\""))),
        ("two numbers", Box::new(|t: String| t.replace(good, " turn=\"1 0\""))),
        ("a turn with no box", Box::new(|t: String| t.replace(" box=\"0 0 3 1\"", ""))),
    ] {
        let edited = repack(&back.bytes, "DiaCraft/document.xml", change);
        let report = read_report(&edited);
        assert_eq!(report.warned("diacraft_group_turn_unread"), 1, "{what}: {:?}", report.warnings);
        let read = open_bytes(edited);
        let h = group_of(&read.doc);
        assert_frame(what, h, (4.25, 4.0), (1.0, 3.0), 0.0, (0.0, 0.0));
        for i in 0..2 {
            assert!((n(at(h, &[i]), "Angle") - FRAC_PI_2).abs() < 1e-9, "{what}: member {i}");
        }
    }
    // A turn moved by 1E-13 radian is no edit.
    let mut doc = back.doc.clone();
    let id = group_of(&doc).id;
    set_num(crate::write::plan::write_core::shape_mut(&mut doc, 0, id), "Angle", FRAC_PI_2 + 1e-13);
    let same = real(&doc, &back.bytes, &back.index).unwrap();
    assert!(!same.edited && same.bytes == back.bytes, "1E-13 of drift is an edit");
}

#[test]
fn v125_a_picture_in_a_flipped_group_is_written_mirrored_and_in_a_turned_one_turned() {
    let picture = |id: u32| {
        let mut p = picture_shape(id, "Pic", (0.0, 0.0, 2.54, 2.54), &small_png());
        set_num(&mut p, "PinX", 0.5);
        set_num(&mut p, "PinY", 0.5);
        p
    };
    for (what, cell, value, turn, mirrored) in
        [("flipped", "FlipY", 1.0, std::f64::consts::PI, true), ("turned", "Angle", 30f64.to_radians(), 30f64.to_radians(), false)]
    {
        let mut o = open(&letter());
        let first = o.index.next_id(0).unwrap();
        let mut g = group_in(first + 1, "P", (1.0, 1.0), (4.0, 4.0), vec![picture(first)]);
        put(&mut g, cell, value);
        push_shape(&mut o.doc, g);
        let written = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("{what}: not saved: {e}"));
        let content = part(&written.bytes, "content.xml");
        let frame = content.split("<draw:frame").nth(1).unwrap().split('>').next().unwrap().to_owned();
        let written_turn: f64 = frame.split("rotate (").nth(1).and_then(|r| r.split(')').next()).and_then(|a| a.parse().ok()).unwrap_or(0.0);
        assert!((written_turn - turn).abs() < 1e-9, "{what}: {frame}");
        let style = attr(&frame, "draw:style-name").unwrap();
        let start = content.find(&format!("style:name=\"{style}\"")).unwrap();
        let held = &content[start..start + content[start..].find("</style:style>").unwrap()];
        assert_eq!(held.contains("style:mirror=\"horizontal\""), mirrored, "{what}: {held}");
        let (back, report) = reread(&written);
        assert!(report.warnings.is_empty(), "{what}: {:?}", report.warnings);
        let p = at(group_of(&back.doc), &[0]);
        assert_eq!((n(p, "FlipX"), n(p, "FlipY")), (0.0, 0.0), "{what}: no flip of its own");
        assert!(
            p.sheet.cell("Angle").is_none_or(|c| c.value.as_ref().and_then(diacraft_doc::Value::number) == Some(0.0)),
            "{what}: no turn of its own: {}",
            n(p, "Angle")
        );
        assert_no_edit(what, &back);

        // A save into that file that takes the group's pose off, and one that gives it again, keep the picture with no turn or flip of its own.
        let mut held = back;
        for (step, to) in [("off", 0.0), ("on again", value)] {
            let what = format!("{what}, {step}");
            let id = group_of(&held.doc).id;
            // (A read leaves out a turn or flip of 0, so the cell is put, not only set.)
            put(crate::write::plan::write_core::shape_mut(&mut held.doc, 0, id), cell, to);
            let saved = real(&held.doc, &held.bytes, &held.index).unwrap_or_else(|e| panic!("{what}: not saved: {e}"));
            let (read, report) = reread(&saved);
            assert!(report.warnings.is_empty(), "{what}: {:?}", report.warnings);
            let g = group_of(&read.doc);
            assert!((n(g, cell) - to).abs() < 1e-9, "{what}: the reopened group's {cell} is {} and should be {to}", n(g, cell));
            let p = at(g, &[0]);
            for own in ["FlipX", "FlipY", "Angle"] {
                assert!(
                    p.sheet.cell(own).is_none_or(|c| c.value.as_ref().and_then(diacraft_doc::Value::number) == Some(0.0)),
                    "{what}: {own} {}",
                    n(p, own)
                );
            }
            assert_no_edit(&what, &read);
            held = read;
        }
    }
}

// ------------------------------------------------------------------------------------------------------------------------------ R60 reading: members that hold more than the markup says

/// A group of `members` turned `angle` radians and flipped as `flips` says, 4 by 3 inches with its pin at (4, 5).
fn posed(first: u32, members: Vec<Shape>, angle: f64, flips: (bool, bool)) -> Shape {
    let mut g = group_in(first, "K", (4.0, 3.0), (4.0, 5.0), members);
    if angle != 0.0 {
        put(&mut g, "Angle", angle);
    }
    if flips.0 {
        put(&mut g, "FlipX", 1.0);
    }
    if flips.1 {
        put(&mut g, "FlipY", 1.0);
    }
    g
}

/// A member whose pin is not at its middle, and one whose own turn is a formula, come back with their own cells in a turned, flipped or turned and flipped group: the pin and the place of the
/// pin in the frame, the turn and its formula, the flips.
#[test]
fn a_members_own_pin_place_and_turn_formula_come_back_in_every_pose_of_its_group() {
    for (what, angle, flips) in
        [("turned", 0.7, (false, false)), ("flipped", 0.0, (true, false)), ("both and turned", -2.0, (true, true)), ("down", 0.0, (false, true))]
    {
        let (_, written) = saved(|first| {
            let mut off = rect_in(first, "Off", (1.0, 0.5), (1.0, 1.0));
            let sheet = Arc::make_mut(&mut off.sheet);
            sheet.cells.insert(CellName::new("LocPinX"), cell(None, 0.25));
            sheet.cells.insert(
                CellName::new("Angle"),
                diacraft_doc::Cell::read(Some("30 deg"), Some(&30f64.to_radians().to_string()), Some("DEG"), None, &mut 1_000),
            );
            let mut own = rect_in(first + 1, "Own", (1.0, 0.5), (3.0, 2.0));
            put(&mut own, "FlipX", 1.0);
            put(&mut own, "Angle", 0.25);
            posed(first + 2, vec![off, own], angle, flips)
        });
        assert_eq!(written.notes, [], "{what}");
        let (back, report) = reread(&written);
        assert!(report.warnings.is_empty(), "{what}: {:?}", report.warnings);
        let k = group_of(&back.doc);
        near(&format!("{what} group Angle"), n(k, "Angle"), angle);
        let (off, own) = (at(k, &[0]), at(k, &[1]));
        for (name, want) in [("PinX", 1.0), ("PinY", 1.0), ("LocPinX", 0.25), ("Angle", 30f64.to_radians()), ("FlipX", 0.0), ("FlipY", 0.0)] {
            near(&format!("{what} Off {name}"), n(off, name), want);
        }
        assert_eq!(off.sheet.cell("Angle").and_then(|c| c.formula.text()), Some("30 deg"), "{what}: the formula of the turn");
        for (name, want) in [("PinX", 3.0), ("PinY", 2.0), ("Angle", 0.25), ("FlipX", 1.0), ("FlipY", 0.0)] {
            near(&format!("{what} Own {name}"), n(own, name), want);
        }
        assert_no_edit(what, &back);
    }
}

/// A bent connector of a flipped or turned group reads back with its route in its own axes, as the session has it.
#[test]
fn a_bent_connector_of_a_posed_group_keeps_its_route() {
    for (what, angle, flips) in
        [("across", 0.0, (true, false)), ("down", 0.0, (false, true)), ("turned", 1.0, (false, false)), ("both ways", 0.3, (true, true))]
    {
        let (_, written) = saved(|first| {
            let mut c = connector(first, (0.5 * 2.54, 0.5 * 2.54, 3.5 * 2.54, 0.5 * 2.54));
            let sheet = Arc::make_mut(&mut c.sheet);
            let mut geometry = Section::new("Geometry", Some(0));
            for (i, (kind, x, y)) in [("MoveTo", 0.0, 0.0), ("LineTo", 0.0, 1.0), ("LineTo", 3.0, 1.0), ("LineTo", 3.0, 0.0)].into_iter().enumerate()
            {
                let mut row = Row { row_type: Some(Arc::from(kind)), ix: Some(i as u32 + 1), ..Row::default() };
                row.cells.insert(CellName::new("X"), cell(None, x));
                row.cells.insert(CellName::new("Y"), cell(None, y));
                geometry.rows.push(Arc::new(row));
            }
            sheet.sections.retain(|s| s.name.as_str() != "Geometry");
            sheet.sections.push(Arc::new(geometry));
            posed(first + 1, vec![c, rect_in(first + 2, "R", (0.5, 0.5), (0.25, 2.5))], angle, flips)
        });
        let (back, report) = reread(&written);
        assert!(report.warnings.is_empty(), "{what}: {:?}", report.warnings);
        let line = at(group_of(&back.doc), &[0]);
        for (name, want) in [("BeginX", 0.5), ("BeginY", 0.5), ("EndX", 3.5), ("EndY", 0.5)] {
            near(&format!("{what} {name}"), n(line, name), want);
        }
        let section = line.sheet.sections.iter().find(|s| s.name.as_str() == "Geometry").unwrap_or_else(|| panic!("{what}: no route"));
        let rows: Vec<(f64, f64)> = section
            .rows
            .iter()
            .map(|r| {
                let of = |name: &str| r.cells.get(name).and_then(|c| c.value.as_ref()?.number()).unwrap_or(f64::NAN);
                (of("X"), of("Y"))
            })
            .collect();
        for ((x, y), (wx, wy)) in rows.iter().zip([(0.0, 0.0), (0.0, 1.0), (3.0, 1.0), (3.0, 0.0)]) {
            assert!((x - wx).abs() < 1e-3 && (y - wy).abs() < 1e-3, "{what}: route {rows:?}");
        }
        assert_eq!(rows.len(), 4, "{what}: {rows:?}");
        assert_no_edit(what, &back);
    }
}

/// A group with a face and no entry takes the face's whole pose, which is what a file another program saved without DiaCraft's document file holds.
#[test]
fn a_faced_group_without_the_document_file_takes_the_pose_of_its_face() {
    let (_, written) = saved(|first| v118_group(first, Vec::new()));
    let bare = repack(&written.bytes, "DiaCraft/document.xml", |_| "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<x/>".to_owned());
    let back = open_bytes(bare);
    let g = group_of(&back.doc);
    assert_frame("G by its face", g, (5.5, 5.0), (2.0, 2.0), 0.0, (0.0, 1.0));
    assert_frame("T", at(g, &[0]), (1.0, 1.5), (2.0, 1.0), 0.0, (0.0, 0.0));
    assert!(format!("{:?}", g.text).contains("WORD"));
}

/// A group of a face and a turn inside a turned group: each takes the frame its entry keeps, inner groups first.
#[test]
fn a_turned_group_inside_a_flipped_group_that_is_inside_a_turned_group_reads_back_at_every_level() {
    let (_, written) = saved(|first| {
        let leaf = right_triangle(first, "L", (1.0, 0.5), (0.5, 0.5));
        let mut inner = group_in(first + 1, "In", (2.0, 1.0), (1.5, 1.0), vec![leaf]);
        put(&mut inner, "Angle", 0.9);
        let mut mid = group_in(first + 2, "Mid", (3.0, 2.0), (2.0, 1.5), vec![inner]);
        put(&mut mid, "FlipX", 1.0);
        let other = rect_in(first + 3, "Q", (0.5, 0.5), (0.25, 0.25));
        let mut out = group_in(first + 4, "Out", (4.0, 3.0), (4.0, 5.0), vec![mid, other]);
        put(&mut out, "Angle", -1.2);
        out
    });
    assert_eq!(written.notes, []);
    let (back, report) = reread(&written);
    assert!(report.warnings.is_empty(), "{:?}", report.warnings);
    let out = group_of(&back.doc);
    near("Out Angle", n(out, "Angle"), -1.2);
    assert_frame("Mid", at(out, &[0]), (2.0, 1.5), (3.0, 2.0), 0.0, (1.0, 0.0));
    assert_frame("In", at(out, &[0, 0]), (1.5, 1.0), (2.0, 1.0), 0.9, (0.0, 0.0));
    assert_frame("L", at(out, &[0, 0, 0]), (0.5, 0.5), (1.0, 0.5), 0.0, (0.0, 0.0));
    assert_no_edit("three levels", &back);
}

/// A member's turn that DiaCraft's data carries (here a formula) is written as the page shows it; a save into the file that turns the group writes the members turned and leaves that data as it
/// was. The markup then says another turn, which stands: the member reads back with its own turn, whether the group is turned further or back upright.
#[test]
fn a_members_carried_turn_stays_its_own_when_a_save_into_the_file_turns_the_group() {
    let formula = || diacraft_doc::Cell::read(Some("30 deg"), Some(&30f64.to_radians().to_string()), Some("DEG"), None, &mut 1_000);
    for (what, angle) in [("turned further", 1.5), ("turned back upright", 0.0)] {
        let (_, written) = saved(|first| {
            let mut member = rect_in(first, "M", (1.0, 0.5), (1.0, 1.0));
            Arc::make_mut(&mut member.sheet).cells.insert(CellName::new("Angle"), formula());
            posed(first + 1, vec![member, rect_in(first + 2, "N", (1.0, 0.5), (3.0, 2.0))], 0.7, (false, false))
        });
        let (mut back, _) = reread(&written);
        let id = group_of(&back.doc).id;
        set_num(crate::write::plan::write_core::shape_mut(&mut back.doc, 0, id), "Angle", angle);
        let turned = real(&back.doc, &back.bytes, &back.index).unwrap_or_else(|e| panic!("{what}: not saved: {e}"));
        let again = open_bytes(turned.bytes.clone());
        let member = at(group_of(&again.doc), &[0]);
        near(&format!("{what}: the member's turn"), n(member, "Angle"), 30f64.to_radians());
        assert_eq!(member.sheet.cell("Angle").and_then(|c| c.formula.text()), Some("30 deg"), "{what}");
    }
}

/// A picture's own flip in a group that is not turned: the markup says it as `style:mirror` and, for `FlipY`, half a turn, DiaCraft's data as the model has it, in both writers.
#[test]
fn a_pictures_own_flip_in_an_upright_group_reads_back_as_the_model_has_it() {
    for (flip_x, flip_y) in [(1.0, 0.0), (0.0, 1.0), (1.0, 1.0)] {
        let what = format!("flips {flip_x} {flip_y}");
        let mut o = open(&letter());
        let first = o.index.next_id(0).unwrap();
        let mut picture = picture_shape(first, "Pic", (0.0, 0.0, 2.54, 2.54), &small_png());
        set_num(&mut picture, "PinX", 0.5);
        set_num(&mut picture, "PinY", 0.5);
        put(&mut picture, "FlipX", flip_x);
        put(&mut picture, "FlipY", flip_y);
        push_shape(&mut o.doc, group_in(first + 1, "P", (1.0, 1.0), (4.0, 4.0), vec![picture]));
        let written = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("{what}: not saved: {e}"));
        let (mut held, report) = reread(&written);
        assert!(report.warnings.is_empty(), "{what}: {:?}", report.warnings);
        let own = |doc: &Document| {
            let p = at(group_of(doc), &[0]);
            (n(p, "FlipX"), n(p, "FlipY"), n(p, "Angle"))
        };
        assert_eq!(own(&held.doc), (flip_x, flip_y, 0.0), "{what}");
        assert_no_edit(&what, &held);

        // Taken off in the file it was written to, and given again.
        for (step, (x, y)) in [("off", (0.0, 0.0)), ("on again", (flip_x, flip_y))] {
            let what = format!("{what}, {step}");
            let id = group_of(&held.doc).id;
            let group = crate::write::plan::write_core::shape_mut(&mut held.doc, 0, id);
            let member = Arc::make_mut(group.children.get_mut(0).unwrap());
            put(member, "FlipX", x);
            put(member, "FlipY", y);
            let saved = real(&held.doc, &held.bytes, &held.index).unwrap_or_else(|e| panic!("{what}: not saved: {e}"));
            let (read, report) = reread(&saved);
            assert!(report.warnings.is_empty(), "{what}: {:?}", report.warnings);
            assert_eq!(own(&read.doc), (x, y, 0.0), "{what}");
            assert_no_edit(&what, &read);
            held = read;
        }
    }
}

/// A flip of one member of a group of the file, turned, flipped or upright, saved into the file, reads back as that member's own flip and no more (the bullet on flips, item 5).
#[test]
fn v125_a_flip_of_a_member_of_a_posed_group_of_the_file_reads_back_as_its_own() {
    for (pose, angle, group_flips) in [("upright", 0.0, (false, false)), ("flipped", 0.0, (false, true)), ("turned and flipped", 0.7, (true, false))]
    {
        let (_, written) = saved(|first| {
            let mut picture = picture_shape(first + 2, "Pic", (0.0, 0.0, 2.54, 2.54), &small_png());
            set_num(&mut picture, "PinX", 2.5);
            set_num(&mut picture, "PinY", 0.5);
            let members = vec![rect_in(first, "M", (1.0, 0.5), (1.0, 1.0)), picture, connector(first + 3, (1.0, 5.0, 6.0, 6.0))];
            posed(first + 1, members, angle, group_flips)
        });
        for (k, member) in ["rectangle", "picture", "line"].into_iter().enumerate() {
            for (flip_x, flip_y) in [(1.0, 0.0), (0.0, 1.0)] {
                let what = format!("{pose} group, {member}, flips {flip_x} {flip_y}");
                let (mut back, _) = reread(&written);
                let id = group_of(&back.doc).id;
                let group = crate::write::plan::write_core::shape_mut(&mut back.doc, 0, id);
                let shape = Arc::make_mut(group.children.get_mut(k).unwrap());
                put(shape, "FlipX", flip_x);
                put(shape, "FlipY", flip_y);
                let flipped = real(&back.doc, &back.bytes, &back.index).unwrap_or_else(|e| panic!("{what}: not saved: {e}"));
                let (read, report) = reread(&flipped);
                assert!(report.warnings.is_empty(), "{what}: {:?}", report.warnings);
                let shape = at(group_of(&read.doc), &[k]);
                assert_eq!((n(shape, "FlipX"), n(shape, "FlipY")), (flip_x, flip_y), "{what}");
                assert_no_edit(&what, &read);
            }
        }
    }
}
