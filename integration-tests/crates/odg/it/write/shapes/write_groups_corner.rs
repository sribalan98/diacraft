//! **A group a connector is glued to keeps its frame when the frame is the box of its members and only its local pin is elsewhere**:
//! a UML classifier holds its local pin at its bottom left corner. Other programs end the glue on the members' box, which is the group's frame, so nothing is lost in them; DiaCraft reads the frame
//! from the group's entry in its document file, so the pin comes back where it was and the save says nothing of it, in a new package and in a save into an opened one.

use std::sync::Arc;

use diacraft_doc::{CellName, Document, Shape, Text, TextPart};
use diacraft_odg::{SaveNote, WriteOptions, write_with};

use crate::support::drawing::{Drawing, cm};
use crate::write::plan::write_core::{custom, open, open_bytes, real};
use crate::write::shapes::write_groups::{cell, group, member, num};
use crate::write::shapes::write_new::{connector, glue, glue_part, push_shape};

/// How the connector of a case is glued.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Glue {
    /// Not glued: a control.
    Not,
    /// The shape itself (dynamic glue).
    Shape,
    /// A connection point of the group.
    Point,
    /// Its two ends to a connection point of each of two groups.
    Two,
}

/// A group named `name` of two members that take up exactly its frame, (`x0`, 12) to (`x0` + 8, 18) centimetres on the page, with its local pin at its bottom left corner by `Width*0` and
/// `Height*0` (a UML classifier's), holding `words` when there are any; `margin` makes the frame that many centimetres wider than the members' box.
fn cornered(first: u32, name: &str, x0: f64, words: Option<&str>, margin: f64) -> Shape {
    let members = vec![member(first, "A", (4.0, 2.0), (2.0, 1.0)), member(first + 1, "B", (3.0, 3.0), (6.5, 4.5))];
    let mut g = group(first + 2, (x0, 12.0, x0 + 8.0 + margin, 18.0), members);
    let sheet = Arc::make_mut(&mut g.sheet);
    for (cell_name, formula, value) in
        [("PinX", None, cm(x0)), ("PinY", None, cm(12.0)), ("LocPinX", Some("Width*0"), 0.0), ("LocPinY", Some("Height*0"), 0.0)]
    {
        sheet.cells.insert(CellName::new(cell_name), cell(formula, value));
    }
    g.name = Some(Arc::from(name));
    g.name_u = Some(Arc::from(name));
    if let Some(words) = words {
        g.text = Some(Arc::new(Text { parts: vec![TextPart::Chars(Arc::from(words))], ..Text::default() }));
    }
    g
}

/// The paths of the page's groups, by name.
fn path_of(doc: &Document, name: &str) -> usize {
    doc.pages.get(0).unwrap().shapes.iter().position(|s| s.name_u.as_deref() == Some(name)).unwrap_or_else(|| panic!("no shape named {name}"))
}

/// The frame cells of the group `name` and the frame of each member.
fn frames(doc: &Document, name: &str) -> Vec<f64> {
    let at = path_of(doc, name);
    let mut out: Vec<f64> = ["PinX", "PinY", "Width", "Height", "LocPinX", "LocPinY"].iter().map(|c| num(doc, &[at], c)).collect();
    for k in 0..2 {
        out.extend(["PinX", "PinY", "Width", "Height"].iter().map(|c| num(doc, &[at, k], c)));
    }
    out
}

/// The connections of the page as (the name of what is glued to, the part of it, which end).
fn glued(doc: &Document) -> Vec<(String, Option<u32>, String)> {
    let page = doc.pages.get(0).unwrap();
    let name_of = |id: u32| page.shapes.iter().find(|s| s.id == id).and_then(|s| s.name_u.as_deref().map(str::to_owned)).unwrap_or_default();
    let mut out: Vec<_> = page.connects.iter().map(|c| (name_of(c.to_sheet), c.to_part, c.from_cell.as_deref().unwrap_or("").to_owned())).collect();
    out.sort();
    out
}

fn frame_notes(notes: &[SaveNote]) -> Vec<&SaveNote> {
    notes.iter().filter(|n| matches!(n, SaveNote::GroupFrameNotKept { .. })).collect()
}

/// A drawing holding a cornered group (two for [`Glue::Two`]) and a connector glued as `how` says. → the drawing as opened and the names of the groups.
fn drawn(how: Glue, words: Option<&str>, margin: f64) -> (crate::write::plan::write_core::Open, Vec<&'static str>) {
    let mut o = open(&Drawing::a4().page(&custom("s1", "1cm")));
    let first = o.index.next_id(0).unwrap();
    let g = cornered(first, "Class", 3.0, words, margin);
    let gid = g.id;
    push_shape(&mut o.doc, g);
    let mut names = vec!["Class"];
    let mut next = gid + 1;
    let mut other = None;
    if how == Glue::Two {
        let g = cornered(next, "Interface", 13.0, words, margin);
        other = Some(g.id);
        next = g.id + 1;
        push_shape(&mut o.doc, g);
        names.push("Interface");
    }
    if how != Glue::Not {
        push_shape(&mut o.doc, connector(next, (2.0, 22.0, 12.0, 20.0)));
        match how {
            Glue::Shape => glue_part(&mut o.doc, next, true, gid, 3),
            Glue::Point => glue(&mut o.doc, next, true, gid, 1),
            Glue::Two => {
                glue(&mut o.doc, next, true, gid, 1);
                glue(&mut o.doc, next, false, other.unwrap(), 0);
            }
            Glue::Not => {}
        }
    }
    (o, names)
}

/// Saves `o` (a new package for `fresh`, else into the file it was read from), reads it back and holds the groups' frames, members and glue as the model has them, with no note of a frame; a save of
/// what was read is no edit.
#[track_caller]
fn assert_kept(how: Glue, words: Option<&str>, fresh: bool) {
    let what = format!("{how:?}, words {words:?}, new package {fresh}");
    let (o, names) = drawn(how, words, 0.0);
    let saved = if fresh {
        write_with(&o.doc, None, &WriteOptions::default()).unwrap_or_else(|e| panic!("{what}: not saved: {e}"))
    } else {
        real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("{what}: not saved: {e}"))
    };
    assert!(frame_notes(&saved.notes).is_empty(), "{what}: the frames are kept and the save says nothing of them: {:?}", saved.notes);
    let back = open_bytes(saved.bytes.clone());
    for name in &names {
        let (read, had) = (frames(&back.doc, name), frames(&o.doc, name));
        assert!(read.iter().zip(&had).all(|(a, b)| (a - b).abs() < 1e-9), "{what}: {name}: read {read:?}, the model {had:?}");
    }
    assert_eq!(glued(&back.doc), glued(&o.doc), "{what}: the glue is as it was");
    let again = real(&back.doc, &saved.bytes, &back.index).unwrap_or_else(|e| panic!("{what}: not saved again: {e}"));
    assert!(!again.edited && again.bytes == saved.bytes, "{what}: what was read is saved as no edit");
}

#[test]
fn a_group_with_a_corner_pin_keeps_it_while_nothing_is_glued_to_it() {
    for words in [Some("ClassName"), None] {
        for fresh in [true, false] {
            assert_kept(Glue::Not, words, fresh);
        }
    }
}

#[test]
fn a_connector_glued_to_the_shape_leaves_the_corner_pin_of_a_group_whose_frame_is_its_members_box() {
    for words in [Some("ClassName"), None] {
        for fresh in [true, false] {
            assert_kept(Glue::Shape, words, fresh);
        }
    }
}

#[test]
fn a_connector_glued_to_a_connection_point_leaves_the_corner_pin_of_a_group_whose_frame_is_its_members_box() {
    for words in [Some("ClassName"), None] {
        for fresh in [true, false] {
            assert_kept(Glue::Point, words, fresh);
        }
    }
}

#[test]
fn two_groups_joined_by_a_connector_both_keep_their_corner_pins() {
    for words in [Some("ClassName"), None] {
        for fresh in [true, false] {
            assert_kept(Glue::Two, words, fresh);
        }
    }
}

/// A glued group whose frame is **not** the box of its members keeps its frame too: another program ends the
/// connector on the members' box, and DiaCraft reads the group back on the frame the session has, its connection points with it.
#[test]
fn a_glued_group_whose_frame_is_larger_than_its_members_box_keeps_its_frame() {
    for fresh in [true, false] {
        let (o, names) = drawn(Glue::Shape, None, 2.0);
        let saved = if fresh { write_with(&o.doc, None, &WriteOptions::default()).unwrap() } else { real(&o.doc, &o.bytes, &o.index).unwrap() };
        assert!(frame_notes(&saved.notes).is_empty(), "new package {fresh}: {:?}", saved.notes);
        let back = open_bytes(saved.bytes.clone());
        for name in &names {
            let (read, had) = (frames(&back.doc, name), frames(&o.doc, name));
            assert!(read.iter().zip(&had).all(|(a, b)| (a - b).abs() < 1e-9), "{name}: read {read:?}, the model {had:?}");
        }
        let at = path_of(&back.doc, "Class");
        assert!((num(&back.doc, &[at], "Width") - cm(10.0)).abs() < 1e-9, "read back on its frame, a margin wider than the box");
        assert_eq!(glued(&back.doc), glued(&o.doc), "the glue is as it was");
    }
}
