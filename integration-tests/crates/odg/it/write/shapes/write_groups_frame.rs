//! **A group's frame that is not the box of its members is kept in DiaCraft's document file**. A `draw:g` has no frame and the reader makes a group the box of its
//! members; a group whose name is its own on its page, with no connector glued to it, has its frame in its entry (`box` and `frame`), which the reader puts over the box while the box of the
//! members it finds is the one the frame was written beside. The markup is what it was: the members on the page, so other programs read the group as the box of its members. A flat drawing, an
//! unnamed group and a group a connector is glued to whose frame is not the members' box keep the note (`write_groups.rs`, `write_groups_turned.rs`). **And a group's own outline is no edit of its element**: its `Geometry` rides
//! in its entry, while a member's outline is its own element's edit, refused for the kinds that have none to write, as before.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, Row, Section, Shape, Value};
use diacraft_odg::{Limits, SaveNote, read};

use crate::ext::carry::repack;
use crate::support::drawing::{Drawing, cm};
use crate::write::plan::write_core::{custom, open, open_bytes, part, real};
use crate::write::shapes::write_groups::{group, member, num};
use crate::write::shapes::write_new::push_shape;

/// A group named `name` whose frame is `frame` (centimetres on the page, y up) holding A (4 by 2 centimetres, its pin at (2, 1) in the group) and B (3 by 3, at (6.5, 4.5)): the members take
/// up (0, 0) to (8, 6) of the group's frame, so a frame of (10, 12, 18, 18) is their box and a larger one is not.
fn roomy(first: u32, name: Option<&str>, frame: (f64, f64, f64, f64)) -> Shape {
    let members = vec![member(first, "A", (4.0, 2.0), (2.0, 1.0)), member(first + 1, "B", (3.0, 3.0), (6.5, 4.5))];
    let mut g = group(first + 2, frame, members);
    if let Some(name) = name {
        g.name = Some(Arc::from(name));
        g.name_u = Some(Arc::from(name));
    }
    g
}

/// The notes of a save that say a group's frame is not kept.
fn frame_notes(notes: &[SaveNote]) -> usize {
    notes.iter().filter(|n| matches!(n, SaveNote::GroupFrameNotKept { .. })).count()
}

/// The frame cells of the shape at `path` of page 0, and those of its members, as numbers.
fn frames(doc: &Document, path: &[usize], members: usize) -> Vec<f64> {
    let mut out: Vec<f64> = ["PinX", "PinY", "Width", "Height", "LocPinX", "LocPinY"].iter().map(|c| num(doc, path, c)).collect();
    for k in 0..members {
        let mut at = path.to_vec();
        at.push(k);
        out.extend(["PinX", "PinY", "Width", "Height"].iter().map(|c| num(doc, &at, c)));
    }
    out
}

#[track_caller]
fn assert_same(a: &[f64], b: &[f64], what: &str) {
    assert_eq!(a.len(), b.len(), "{what}");
    assert!(a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-9), "{what}: {a:?} against {b:?}");
}

/// The regression: a group named `Roomy` whose frame (10, 12) to (20, 19) is a margin wider and taller than its members' box. The save says nothing of the frame, the markup writes the members
/// on the page where they are (as for the box: A at 10 cm, B at 14.5 cm) and holds no frame of the group, the document file's entry for the group holds the members' box in its frame and the
/// frame, and the file reads back with the frame and the members where the model has them; a save of what was read is no edit. A pin set away from the middle is kept the same way.
#[test]
fn a_named_group_whose_frame_is_not_its_members_box_keeps_its_frame_and_reads_back_as_the_model_has_it() {
    for (what, frame, pin) in [
        ("a margin", (10.0, 12.0, 20.0, 19.0), None),
        ("a pin away from the middle", (10.0, 12.0, 18.0, 18.0), Some((1.0, 2.0))),
        ("a margin and a pin away from the middle", (9.0, 11.0, 20.0, 19.0), Some((3.0, 0.5))),
    ] {
        let mut o = open(&Drawing::a4().page(&custom("s1", "1cm")));
        let first = o.index.next_id(0).unwrap();
        let mut g = roomy(first, Some("Roomy"), frame);
        if let Some((lx, ly)) = pin {
            // The pin stays where it is on the page, and the local pin moves: the frame is where it was.
            let sheet = Arc::make_mut(&mut g.sheet);
            let (x0, y0) = (frame.0, frame.1);
            for (name, v) in [("LocPinX", cm(lx)), ("LocPinY", cm(ly)), ("PinX", cm(x0 + lx)), ("PinY", cm(y0 + ly))] {
                sheet.cells.insert(CellName::new(name), Cell::read(None, Some(&v.to_string()), Some("IN"), None, &mut 1_000));
            }
        }
        push_shape(&mut o.doc, g);
        let saved = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("{what}: not saved: {e}"));
        assert_eq!(frame_notes(&saved.notes), 0, "{what}: the frame is kept, and the save says nothing of it: {:?}", saved.notes);
        // The markup: the members on the page, as for a group that is their box; the group has no frame of its own.
        let content = part(&saved.bytes, "content.xml");
        let g_tag = content.split("<draw:g").nth(1).unwrap().split('>').next().unwrap().to_owned();
        assert!(!g_tag.contains("svg:x") && !g_tag.contains("svg:width"), "{what}: {g_tag}");
        assert!(content.contains(&format!("svg:x=\"{}cm\"", frame.0)), "{what}: A where it is on the page: {content}");
        // The document file: the group's entry holds its members' box in its frame and the frame.
        let docfile = part(&saved.bytes, "DiaCraft/document.xml");
        let at = docfile.find("name=\"Roomy\"").unwrap_or_else(|| panic!("{what}: an entry for the group: {docfile}"));
        let (start, end) = (docfile[..at].rfind('<').unwrap(), at + docfile[at..].find('>').unwrap());
        let entry = &docfile[start..end];
        assert!(entry.contains(" box=\"") && entry.contains(" frame=\""), "{what}: the entry keeps the frame: {docfile}");
        // Read back: the frame the model has, the members where they were in it.
        let back = open_bytes(saved.bytes.clone());
        assert_same(&frames(&back.doc, &[1], 2), &frames(&o.doc, &[1], 2), what);
        let (_, report) = read(&saved.bytes, &Limits::default()).unwrap();
        assert_eq!(report.warned("diacraft_group_frame_stale"), 0, "{what}: {:?}", report.warnings);
        let again = real(&back.doc, &saved.bytes, &back.index).unwrap();
        assert!(!again.edited && again.bytes == saved.bytes, "{what}: what was read is saved as no edit");
    }
}

/// **The pin at the middle is judged at the precision the frame is written with**: a frame as wide as an A4 page, 21 centimetres, is written `8.267716535433` inches wide with its
/// pin `4.133858267717`, which is not exactly half of the size written (a model whose own values were rounded to nine places gives the same). The group read back holds `Width*0.5` for its local pin, as
/// the model has, and a save of what was read is no edit.
#[test]
fn a_frame_whose_written_pin_is_half_its_written_size_to_the_last_digit_reads_back_with_the_formula_for_the_middle() {
    let mut o = open(&Drawing::a4().page(&custom("s1", "1cm")));
    let first = o.index.next_id(0).unwrap();
    let mut g = roomy(first, Some("Wide"), (10.0, 12.0, 31.0, 19.0));
    for (name, text) in [("LocPinX", "Width*0.5"), ("LocPinY", "Height*0.5")] {
        let sheet = Arc::make_mut(&mut g.sheet);
        let value = sheet.cell(name).and_then(|c| c.value.clone());
        sheet.cells.insert(CellName::new(name), Cell::with_formula(text, value).with_unit("IN"));
    }
    push_shape(&mut o.doc, g);
    let saved = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("not saved: {e}"));
    let docfile = part(&saved.bytes, "DiaCraft/document.xml");
    assert!(
        docfile.contains("8.267716535433") && docfile.contains("4.133858267717"),
        "the frame is written as the page of 21 centimetres: {docfile}"
    );
    let back = open_bytes(saved.bytes.clone());
    let read = back.doc.pages.get(0).unwrap().shapes.get(1).unwrap().clone();
    assert_eq!(read.sheet.cell("LocPinX").and_then(|c| c.formula.text()), Some("Width*0.5"), "the local pin at the middle is the formula");
    assert_eq!(read.sheet.cell("LocPinY").and_then(|c| c.formula.text()), Some("Height*0.5"));
    let again = real(&back.doc, &saved.bytes, &back.index).unwrap();
    assert!(!again.edited && again.bytes == saved.bytes, "what was read is saved as no edit");
}

/// The stamp: **another program that moved a member** made another group, whose box is not the one the frame was written beside: the reader keeps the box, says so once, and counts the frame as
/// stale; **one that moved the whole group** moved every member by as much, the box is the same size, and the frame moves with them.
#[test]
fn a_frame_whose_members_another_program_moved_apart_is_left_out_and_one_moved_whole_is_kept() {
    let mut o = open(&Drawing::a4().page(&custom("s1", "1cm")));
    let first = o.index.next_id(0).unwrap();
    push_shape(&mut o.doc, roomy(first, Some("Roomy"), (10.0, 12.0, 20.0, 19.0)));
    let saved = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("not saved: {e}"));
    // B is the second member, written at 15 cm across (its left side, 5 cm into the group): another program moves it 1 cm to the right, out of the box.
    let content = part(&saved.bytes, "content.xml");
    assert_eq!(content.matches("svg:x=\"15cm\"").count(), 1, "{content}");
    assert_eq!(content.matches("svg:x=\"10cm\"").count(), 1, "{content}");
    let apart = repack(&saved.bytes, "content.xml", |text| text.replacen("svg:x=\"15cm\"", "svg:x=\"16cm\"", 1));
    let (doc, report) = read(&apart, &Limits::default()).unwrap();
    assert_eq!(report.warned("diacraft_group_frame_stale"), 1, "{:?}", report.warnings);
    assert!(report.carry.stale >= 1, "{:?}", report.carry);
    // The box of the members as they are now: A from 10 cm, B to 19 cm; 6 cm high.
    let (w, h) = (num(&doc, &[1], "Width"), num(&doc, &[1], "Height"));
    assert!((w - cm(9.0)).abs() < 1e-9 && (h - cm(6.0)).abs() < 1e-9, "the box: {w} by {h}");
    assert!((num(&doc, &[1], "PinX") - cm(14.5)).abs() < 1e-9, "the box's middle");
    // The whole group moved 2 cm to the right: both members, so the box is the size it was, and the frame is kept, moved with them.
    let whole = repack(&saved.bytes, "content.xml", |text| {
        text.replacen("svg:x=\"15cm\"", "svg:x=\"17cm\"", 1).replacen("svg:x=\"10cm\"", "svg:x=\"12cm\"", 1)
    });
    let (doc, report) = read(&whole, &Limits::default()).unwrap();
    assert_eq!(report.warned("diacraft_group_frame_stale"), 0, "{:?}", report.warnings);
    let model = frames(&o.doc, &[1], 2);
    let moved = frames(&doc, &[1], 2);
    assert!((moved[0] - (model[0] + cm(2.0))).abs() < 1e-9, "the pin moved with the members: {} against {}", moved[0], model[0]);
    assert_same(&moved[1..], &model[1..], "the rest of the frame and the members in it");
}

/// Nested: an inner group with a margin inside an outer group whose frame is larger than its leaves too: both named, both kept, no note, and the file reads back with both frames and the leaves
/// where they were.
#[test]
fn an_inner_and_an_outer_group_whose_frames_are_not_their_leaves_box_both_keep_them() {
    let mut o = open(&Drawing::a4().page(&custom("s1", "1cm")));
    let first = o.index.next_id(0).unwrap();
    // The inner group: A in a frame 6 by 4 whose lower-left is (2, 1) in the outer's frame; A (4 by 2) at (2, 1) in the inner's frame takes up (0, 0) to (4, 2).
    let mut inner = group(first + 1, (2.0, 1.0, 8.0, 5.0), vec![member(first, "A", (4.0, 2.0), (2.0, 1.0))]);
    inner.name_u = Some(Arc::from("Inner"));
    // The outer group: (10, 12) to (18, 18) on the page; its leaves take up (2, 1) to (8, 6) of it.
    let mut outer = group(first + 3, (10.0, 12.0, 18.0, 18.0), vec![inner, member(first + 2, "B", (2.0, 2.0), (7.0, 5.0))]);
    outer.name_u = Some(Arc::from("Outer"));
    push_shape(&mut o.doc, outer);
    let saved = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("not saved: {e}"));
    assert_eq!(frame_notes(&saved.notes), 0, "{:?}", saved.notes);
    let back = open_bytes(saved.bytes.clone());
    assert_same(&frames(&back.doc, &[1], 2), &frames(&o.doc, &[1], 2), "the outer group and its members");
    assert_same(&frames(&back.doc, &[1, 0], 1), &frames(&o.doc, &[1, 0], 1), "the inner group and its member");
    let again = real(&back.doc, &saved.bytes, &back.index).unwrap();
    assert!(!again.edited && again.bytes == saved.bytes, "what was read is saved as no edit");
}

/// The controls: a group whose frame is the box of its members has no `box` or `frame` in an entry; **an unnamed group** whose frame is not the box keeps its frame in an entry keyed by its place
/// and reads back with it, the save saying nothing.
#[test]
fn a_group_that_is_its_members_box_has_no_kept_frame_and_an_unnamed_one_keeps_its_frame_by_its_place() {
    let mut o = open(&Drawing::a4().page(&custom("s1", "1cm")));
    let first = o.index.next_id(0).unwrap();
    push_shape(&mut o.doc, roomy(first, Some("Snug"), (10.0, 12.0, 18.0, 18.0)));
    let saved = real(&o.doc, &o.bytes, &o.index).unwrap();
    assert_eq!(frame_notes(&saved.notes), 0);
    let docfile = if crate::write::plan::write_core::has_part(&saved.bytes, "DiaCraft/document.xml") {
        part(&saved.bytes, "DiaCraft/document.xml")
    } else {
        String::new()
    };
    assert!(!docfile.contains(" box=\"") && !docfile.contains(" frame=\""), "{docfile}");
    let mut o = open(&Drawing::a4().page(&custom("s1", "1cm")));
    let first = o.index.next_id(0).unwrap();
    push_shape(&mut o.doc, roomy(first, None, (10.0, 12.0, 20.0, 19.0)));
    let saved = real(&o.doc, &o.bytes, &o.index).unwrap();
    assert_eq!(frame_notes(&saved.notes), 0, "{:?}", saved.notes);
    let back = open_bytes(saved.bytes.clone());
    assert_same(&frames(&back.doc, &[1], 2), &frames(&o.doc, &[1], 2), "the unnamed group, read back on its kept frame");
    let again = real(&back.doc, &saved.bytes, &back.index).unwrap();
    assert!(!again.edited && again.bytes == saved.bytes, "what was read is saved as no edit");
}

/// What is left of the note: a frame past the reader's limits (1E9 inches) is kept by no entry, so the group is written as its members and says so, and reads back as the box.
#[test]
fn a_frame_past_the_readers_limits_is_the_one_the_note_is_left_for() {
    let mut o = open(&Drawing::a4().page(&custom("s1", "1cm")));
    let first = o.index.next_id(0).unwrap();
    let mut g = roomy(first, Some("Huge"), (10.0, 12.0, 18.0, 18.0));
    // The pin at the frame's lower-left corner, where the members stand, and a width of two billion inches.
    let sheet = Arc::make_mut(&mut g.sheet);
    for (name, v) in [("Width", 2.0e9), ("LocPinX", 0.0), ("PinX", cm(10.0))] {
        sheet.cells.insert(CellName::new(name), Cell::read(None, Some(&v.to_string()), Some("IN"), None, &mut 1_000));
    }
    push_shape(&mut o.doc, g);
    let saved = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("not saved: {e}"));
    assert_eq!(frame_notes(&saved.notes), 1, "{:?}", saved.notes);
    let back = open_bytes(saved.bytes.clone());
    assert!((num(&back.doc, &[1], "Width") - cm(8.0)).abs() < 1e-9, "the box: {}", num(&back.doc, &[1], "Width"));
}

/// A `Geometry` section of one `MoveTo` and three `LineTo` rows drawing a triangle across the frame, each place a number (inches).
fn triangle(w: f64, h: f64) -> Section {
    let mut geometry = Section::new("Geometry", Some(0));
    for (i, (kind, x, y)) in [("MoveTo", 0.0, 0.0), ("LineTo", w, 0.0), ("LineTo", w / 2.0, h), ("LineTo", 0.0, 0.0)].into_iter().enumerate() {
        let mut row = Row { row_type: Some(Arc::from(kind)), ix: Some(i as u32 + 1), ..Row::default() };
        row.cells.insert(CellName::new("X"), Cell::constant(Value::from_number(x).unwrap()));
        row.cells.insert(CellName::new("Y"), Cell::constant(Value::from_number(y).unwrap()));
        geometry.rows.push(Arc::new(row));
    }
    geometry
}

/// **A group's own outline is no edit of its element**: a group of the file (a `draw:g` of two rectangles) given a figure of its own, and then that figure changed, is saved each time, and the
/// file reads back with the figure; **a member's outline is its own element's edit, as before**: a rectangle's changed outline is refused in words, with nothing written, as it was.
#[test]
fn a_groups_own_outline_rides_in_its_entry_and_a_members_changed_outline_is_refused_as_before() {
    let d = Drawing::a4().page(
        r#"<draw:g draw:name="G"><draw:rect svg:x="2cm" svg:y="3cm" svg:width="4cm" svg:height="2cm"/><draw:rect svg:x="7cm" svg:y="6cm" svg:width="3cm" svg:height="3cm"/></draw:g>"#,
    );
    let o = open(&d);
    let geometry_of =
        |doc: &Document| doc.pages.get(0).unwrap().shapes.get(0).unwrap().sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry").count();
    // The group gains a figure of its own.
    let mut doc = o.doc.clone();
    let (w, h) = (num(&doc, &[0], "Width"), num(&doc, &[0], "Height"));
    {
        let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
        let g = Arc::make_mut(page.shapes.get_mut(0).unwrap());
        Arc::make_mut(&mut g.sheet).sections.push(Arc::new(triangle(w, h)));
    }
    let saved = real(&doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("the group's own figure: {e}"));
    let back = open_bytes(saved.bytes.clone());
    assert_eq!(geometry_of(&back.doc), 1, "the file reads back with the group's figure");
    // The figure changes (as a resize of the group changes its values): saved, and read back changed.
    let mut doc = back.doc.clone();
    {
        let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
        let g = Arc::make_mut(page.shapes.get_mut(0).unwrap());
        let sheet = Arc::make_mut(&mut g.sheet);
        let at = sheet.sections.iter().position(|s| s.name.as_str() == "Geometry").unwrap();
        sheet.sections[at] = Arc::new(triangle(w, h / 2.0));
    }
    let resaved = real(&doc, &saved.bytes, &back.index).unwrap_or_else(|e| panic!("the group's figure changed: {e}"));
    assert!(resaved.edited);
    let again = open_bytes(resaved.bytes.clone());
    let apex = |doc: &Document| {
        let g = doc.pages.get(0).unwrap().shapes.get(0).unwrap();
        let s = g.sheet.sections.iter().find(|s| s.name.as_str() == "Geometry").unwrap();
        s.rows.get(2).unwrap().cells.get("Y").and_then(|c| c.value.as_ref()?.number()).unwrap()
    };
    assert!((apex(&again.doc) - h / 2.0).abs() < 1e-9, "the changed figure: {}", apex(&again.doc));
    // A member's outline changed (a rectangle's): refused in words, as before.
    let mut doc = again.doc.clone();
    {
        let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
        let g = Arc::make_mut(page.shapes.get_mut(0).unwrap());
        let a = Arc::make_mut(g.children.get_mut(0).unwrap());
        let sheet = Arc::make_mut(&mut a.sheet);
        let at = sheet.sections.iter().position(|s| s.name.as_str() == "Geometry").unwrap();
        sheet.sections[at] = Arc::new(triangle(cm(4.0), cm(2.0)));
    }
    let words = real(&doc, &resaved.bytes, &again.index).map(|_| ()).expect_err("a rectangle's outline").to_string();
    assert!(words.contains("a change of the outline of this kind of shape element"), "{words}");
}
