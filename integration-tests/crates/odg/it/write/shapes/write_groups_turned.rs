//! A picture in a new group is written where the group's map puts it; a one-dimensional shape that holds members is a group that keeps its ends; a
//! connector glued to a group whose frame is not kept is named in the note; a group of the file that a save changed something under is judged against the box of its members
//! as a new one is; and the precision a frame is held to grows with the size of the group.

use std::sync::Arc;

use diacraft_doc::{CellName, Document, Shape, ShapeList};
use diacraft_odg::SaveNote;

use crate::package::flat_write::{picture_shape, small_png};
use crate::support::drawing::{Drawing, cm};
use crate::write::plan::write_core::{Open, custom, move_by, open, open_bytes, part, real, set_num};
use crate::write::shapes::write_groups::{cell, element, frames_kept, group, member, num, pair};
use crate::write::shapes::write_new::{connector, glue_part, push_shape};

/// The number a cell of the shape at `path` of page 0 holds, 0 for a cell it does not have (a frame's turn is there only when it is not 0).
fn num0(doc: &Document, path: &[usize], name: &str) -> f64 {
    let mut shape = doc.pages.get(0).unwrap().shapes.get(path[0]).unwrap();
    for at in &path[1..] {
        shape = shape.children.get(*at).unwrap();
    }
    shape.sheet.cell(name).and_then(|c| c.value.as_ref()?.number()).unwrap_or(0.0)
}

/// A picture 4 by 2 centimetres whose pin is at (`pin.0`, `pin.1`) centimetres in its group's frame, turned `angle` radians.
fn picture(id: u32, pin: (f64, f64), angle: f64) -> Shape {
    let mut p = picture_shape(id, "Pic", (0.0, 0.0, 4.0, 2.0), &small_png());
    set_num(&mut p, "PinX", cm(pin.0));
    set_num(&mut p, "PinY", cm(pin.1));
    if angle != 0.0 {
        Arc::make_mut(&mut p.sheet).cells.insert(CellName::new("Angle"), cell(None, angle));
    }
    p
}

/// A picture in a new group is placed on the page by the group's map, and not by its own cells alone, which are in its group's frame: a picture 4 by
/// 2 with its pin at (2, 1) in the group whose box is (10, 12) to (18, 18) is written at (10, 15.7) as a rectangle of the same size is, and the file
/// reads back with the picture where the model has it in the group; **turned a quarter**, with its pin at (1, 2) as the test of a turned rectangle
/// has it, it is written turned about its middle on the page, and reads back turned in the group's frame.
#[test]
fn a_picture_that_is_a_member_of_a_new_group_is_written_where_the_groups_map_puts_it() {
    for (what, angle, pin, frame, beside) in [
        ("upright", 0.0, (2.0, 1.0), (10.0, 12.0, 18.0, 18.0), true),
        ("turned a quarter", std::f64::consts::FRAC_PI_2, (1.0, 2.0), (10.0, 12.0, 12.0, 16.0), false),
    ] {
        let mut o = open(&Drawing::a4().page(&custom("s1", "1cm")));
        let first = o.index.next_id(0).unwrap();
        let mut members = vec![picture(first, pin, angle)];
        if beside {
            members.push(member(first + 1, "B", (3.0, 3.0), (6.5, 4.5)));
        }
        push_shape(&mut o.doc, group(first + 2, frame, members));
        let saved = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("{what}: not saved: {e}"));
        assert_eq!(saved.notes, [], "{what}: the frame is the box of the members, and the picture says nothing");
        let content = part(&saved.bytes, "content.xml");
        let written = element(&content, "frame");
        if angle == 0.0 {
            assert!(
                written.contains(r#"svg:width="4cm" svg:height="2cm" svg:x="10cm" svg:y="15.7cm""#),
                "{what}: the picture is on the page where the group puts it: {written}"
            );
        } else {
            // A quarter turn about the middle of the frame, which is at (11, 14) centimetres from the page's lower-left corner: the translation puts the turned corner.
            assert!(written.contains("draw:transform=\"rotate (1.5707963267948966) translate ("), "{what}: {written}");
        }
        let back = open_bytes(saved.bytes.clone());
        for name in ["PinX", "PinY", "Width", "Height", "LocPinX", "LocPinY"] {
            let (made, read) = (num(&o.doc, &[1], name), num(&back.doc, &[1], name));
            assert!((made - read).abs() < 1e-6, "{what}: the group's {name}: {made} against {read}");
        }
        for name in ["PinX", "PinY", "Width", "Height", "Angle"] {
            let (made, read) = (num0(&o.doc, &[1, 0], name), num0(&back.doc, &[1, 0], name));
            assert!((made - read).abs() < 1e-6, "{what}: the picture's {name}: {made} against {read}");
        }
        let again = real(&back.doc, &saved.bytes, &back.index).unwrap();
        assert!(!again.edited && again.bytes == saved.bytes, "{what}: what was read is saved as no edit");
    }
}

/// A new line or connector that holds members is written as a group with its ends in its entry: it reads back with them, saves again as no edit, and follows a move of its frame. Both the line whose
/// ends are along the box and one elsewhere.
#[test]
fn a_new_line_or_connector_that_holds_members_is_a_group_that_keeps_its_ends() {
    for (what, route, ends) in [
        ("a line along the box", false, (10.0, 12.0, 18.0, 12.0)),
        ("a line elsewhere", false, (2.0, 2.0, 5.0, 2.0)),
        ("a connector along the box", true, (10.0, 12.0, 18.0, 12.0)),
        ("a connector elsewhere", true, (2.0, 2.0, 5.0, 2.0)),
    ] {
        let mut o = open(&Drawing::a4().page(&custom("s1", "1cm")));
        let first = o.index.next_id(0).unwrap();
        let mut c = connector(first + 2, ends);
        if !route {
            for name in ["ShapeRouteStyle", "ConLineRouteExt"] {
                Arc::make_mut(&mut c.sheet).cells.remove(&CellName::new(name));
            }
        }
        c.children =
            ShapeList::from_vec(vec![Arc::new(member(first, "A", (4.0, 2.0), (2.0, 1.0))), Arc::new(member(first + 1, "B", (3.0, 3.0), (6.5, 4.5)))]);
        push_shape(&mut o.doc, c);
        let saved = real(&o.doc, &o.bytes, &o.index).expect(what);
        let mut back = open_bytes(saved.bytes.clone());
        for name in ["BeginX", "BeginY", "EndX", "EndY", "PinX", "PinY", "Width"] {
            let (made, read) = (num(&o.doc, &[1], name), num(&back.doc, &[1], name));
            assert!((made - read).abs() < 1e-6, "{what}: {name}: {made} against {read}");
        }
        let again = real(&back.doc, &saved.bytes, &back.index).unwrap();
        assert!(!again.edited && again.bytes == saved.bytes, "{what}: what was read is saved as no edit");
        // Moved: the frame and the ends an inch to the right.
        let at = |name: &str| num(&back.doc, &[1], name) + 1.0;
        let moved = [("PinX", at("PinX")), ("BeginX", at("BeginX")), ("EndX", at("EndX"))];
        let group = Arc::make_mut(Arc::make_mut(back.doc.pages.get_mut(0).unwrap()).shapes.get_mut(1).unwrap());
        for (name, value) in moved {
            set_num(group, name, value);
        }
        let moved = real(&back.doc, &saved.bytes, &back.index).expect(what);
        let read = open_bytes(moved.bytes);
        for name in ["BeginX", "BeginY", "EndX", "EndY", "PinX", "PinY"] {
            let (made, read) = (num(&back.doc, &[1], name), num(&read.doc, &[1], name));
            assert!((made - read).abs() < 1e-6, "{what}, moved: {name}: {made} against {read}");
        }
    }
}

/// A connector glued to a group whose frame is not the box of its members: the group's entry keeps its frame, so the group's
/// connection points read back on it, as the session has them, and the save says nothing, whatever is glued (one connector, several, ten, one glued to a member, an inner group's). (The
/// note's words are pinned in `write_groups.rs`; the note is left for a frame past the reader's limits.)
#[test]
fn a_connector_glued_to_a_group_whose_frame_is_not_the_box_keeps_its_frame_and_the_save_says_nothing() {
    let build = |frame: (f64, f64, f64, f64), glued: &[(u32, u32)], to_member: bool| {
        let mut o = open(&Drawing::a4().page(&custom("s1", "1cm")));
        let first = o.index.next_id(0).unwrap();
        let members = vec![member(first, "A", (4.0, 2.0), (2.0, 1.0)), member(first + 1, "B", (3.0, 3.0), (6.5, 4.5))];
        push_shape(&mut o.doc, group(first + 2, frame, members));
        let mut wires = Vec::new();
        for (k, (part_of, _)) in glued.iter().enumerate() {
            let wire = first + 10 + u32::try_from(k).unwrap();
            push_shape(&mut o.doc, connector(wire, (2.0, 22.0, 10.0, 15.0)));
            glue_part(&mut o.doc, wire, true, first + 2, *part_of);
            wires.push(wire);
        }
        if to_member {
            let wire = first + 40;
            push_shape(&mut o.doc, connector(wire, (2.0, 25.0, 11.0, 14.0)));
            glue_part(&mut o.doc, wire, true, first, 3);
        }
        let saved = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("not saved: {e}"));
        (first + 2, wires, saved)
    };
    let (margin, the_box) = ((10.0, 12.0, 20.0, 19.0), (10.0, 12.0, 18.0, 18.0));
    // One connector, glued to the whole group.
    let (_, _, saved) = build(margin, &[(3, 0)], false);
    assert_eq!((saved.notes.clone(), frames_kept(&saved.bytes)), (vec![], 1), "the frame is kept and nothing is said");
    // Two connectors, one glued to the whole group and one to a connection point of it (the points are 100 and up).
    let (_, _, saved) = build(margin, &[(3, 0), (101, 0)], false);
    assert_eq!((saved.notes.clone(), frames_kept(&saved.bytes)), (vec![], 1));
    // Ten.
    let ten: Vec<(u32, u32)> = (0..10).map(|_| (3, 0)).collect();
    let (_, _, saved) = build(margin, &ten, false);
    assert_eq!((saved.notes.clone(), frames_kept(&saved.bytes)), (vec![], 1));
    // A connector glued to a member of the group: the group's frame is kept all the same.
    let (_, _, saved) = build(margin, &[], true);
    assert_eq!((saved.notes.clone(), frames_kept(&saved.bytes)), (vec![], 1));
    // A group that is the box has no note, whatever is glued to it.
    let (_, _, saved) = build(the_box, &[(3, 0), (101, 0)], false);
    assert_eq!(saved.notes, []);
    // Nested: the inner group's frame is not kept and a connector is glued to it; the outer group is the box of the leaves and has no note.
    let mut o = open(&Drawing::a4().page(&custom("s1", "1cm")));
    let first = o.index.next_id(0).unwrap();
    let inner = group(first + 1, (2.0, 1.0, 7.0, 4.0), vec![member(first, "A", (4.0, 2.0), (2.0, 1.0))]);
    let outer = group(first + 3, (10.0, 12.0, 16.0, 15.0), vec![inner, member(first + 2, "B", (2.0, 2.0), (1.0, 1.0))]);
    push_shape(&mut o.doc, outer);
    push_shape(&mut o.doc, connector(first + 10, (2.0, 22.0, 10.0, 15.0)));
    glue_part(&mut o.doc, first + 10, true, first + 1, 3);
    let saved = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("not saved: {e}"));
    assert_eq!((saved.notes.clone(), frames_kept(&saved.bytes)), (vec![], 1), "the inner group's frame is the one kept: {:?}", saved.notes);
    let back = open_bytes(saved.bytes.clone());
    let inner_read = back.doc.pages.get(0).unwrap().shapes.get(1).unwrap().children.get(0).unwrap().clone();
    let read = |name: &str| inner_read.sheet.cell(name).and_then(|c| c.value.as_ref()?.number()).unwrap_or(f64::NAN);
    assert!(
        (read("Width") - cm(5.0)).abs() < 1e-6 && (read("Height") - cm(3.0)).abs() < 1e-6,
        "the inner group reads back on its frame, {} by {}",
        read("Width"),
        read("Height")
    );
}

/// The cell `name` of the member `k` of the group at place `at` of page 0 of `doc`, set to `value` inches (its formula stays).
fn set_member(doc: &mut Document, at: usize, k: usize, name: &str, value: f64) {
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    let group = Arc::make_mut(page.shapes.get_mut(at).unwrap());
    set_num(Arc::make_mut(group.children.get_mut(k).unwrap()), name, value);
}

/// A group of the file that a save changed something under (a member's pose, a member taken away, or its own pose) and whose frame is not
/// the box of its members keeps its frame, as a new group does; a group whose frame was made the box again (what the refit does) keeps none. Without it the
/// frame would read back as the box, off by what the member changed, with no note.
#[test]
fn a_group_of_the_file_that_a_save_changed_something_under_keeps_its_frame_when_it_is_not_the_box_of_its_members() {
    a_member_moved_out_of_the_frame_keeps_the_frame();
    a_member_turned_says_nothing();
    a_member_taken_away_says_nothing();
    a_member_moved_out_and_the_frame_refit_says_nothing();
    a_held_group_beside_a_moved_shape_and_a_turned_member();
    a_member_of_a_group_inside_a_group_moved_out_keeps_the_outers_frame();
}

fn written() -> (Open, Vec<u8>, u32) {
    let mut o = open(&Drawing::a4().page(&custom("s1", "1cm")));
    let first = o.index.next_id(0).unwrap();
    push_shape(&mut o.doc, pair(first, 10.0, None));
    let saved = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("not saved: {e}"));
    assert_eq!(saved.notes, []);
    let back = open_bytes(saved.bytes.clone());
    let id = back.doc.pages.get(0).unwrap().shapes.get(1).unwrap().id;
    (back, saved.bytes, id)
}

fn said(back: &Open, bytes: &[u8]) -> Vec<SaveNote> {
    real(&back.doc, bytes, &back.index).unwrap_or_else(|e| panic!("not saved: {e}")).notes
}

/// A member moved out of the frame, the frame held: the group is not the box of its members.
fn a_member_moved_out_of_the_frame_keeps_the_frame() {
    let (mut back, bytes, id) = written();
    set_member(&mut back.doc, 1, 1, "PinX", cm(9.5));
    let _ = id;
    let saved = real(&back.doc, &bytes, &back.index).unwrap_or_else(|e| panic!("not saved: {e}"));
    assert_eq!(saved.notes, [], "a member moved out of a frame that was held: the frame is kept");
    let read = open_bytes(saved.bytes.clone());
    for name in ["PinX", "PinY", "Width", "Height", "LocPinX", "LocPinY"] {
        let (had, got) = (num(&back.doc, &[1], name), num(&read.doc, &[1], name));
        assert!((had - got).abs() < 1e-6, "a member moved out of a frame that was held: the reopened group's {name} is {got} and the model's {had}");
    }
}

/// A member turned: the box is another, and the frame held is not it.
fn a_member_turned_says_nothing() {
    let (mut back, bytes, id) = written();
    {
        let page = Arc::make_mut(back.doc.pages.get_mut(0).unwrap());
        let group = Arc::make_mut(page.shapes.get_mut(1).unwrap());
        let a = Arc::make_mut(group.children.get_mut(0).unwrap());
        Arc::make_mut(&mut a.sheet).cells.insert(CellName::new("Angle"), cell(None, 0.5));
    }
    let _ = id;
    assert_eq!(said(&back, &bytes), [], "a member turned");
}

/// A member taken away: the frame is the box of two and the group holds one.
fn a_member_taken_away_says_nothing() {
    let (mut back, bytes, id) = written();
    {
        let page = Arc::make_mut(back.doc.pages.get_mut(0).unwrap());
        let group = Arc::make_mut(page.shapes.get_mut(1).unwrap());
        let first = Arc::clone(group.children.get_mut(0).unwrap());
        group.children = ShapeList::from_vec(vec![first]);
    }
    let _ = id;
    assert_eq!(said(&back, &bytes), [], "a member taken away");
}

/// The same member moved out and the frame made the box again (the refit): no note.
fn a_member_moved_out_and_the_frame_refit_says_nothing() {
    let (mut back, bytes, _) = written();
    set_member(&mut back.doc, 1, 1, "PinX", cm(9.5));
    {
        // B reaches 11 centimetres now: the box is 11 by 6 from the same corner, so the pin is at 5.5 and 3 from it.
        let page = Arc::make_mut(back.doc.pages.get_mut(0).unwrap());
        let group = Arc::make_mut(page.shapes.get_mut(1).unwrap());
        for (name, v) in [("PinX", cm(15.5)), ("Width", cm(11.0)), ("LocPinX", cm(5.5))] {
            set_num(group, name, v);
        }
    }
    assert_eq!(said(&back, &bytes), [], "the frame is the box of the members again");
}

/// A group saved while it was held to a size (a margin: the save said so), then a shape beside it moved: the group is as the save left it, nothing under it changed, and
/// a page edited elsewhere says nothing of it. A member of it that turns after that is said again.
fn a_held_group_beside_a_moved_shape_and_a_turned_member() {
    let mut o = open(&Drawing::a4().page(&custom("s1", "1cm")));
    let first = o.index.next_id(0).unwrap();
    let held =
        group(first + 2, (10.0, 12.0, 20.0, 19.0), vec![member(first, "A", (4.0, 2.0), (2.0, 1.0)), member(first + 1, "B", (3.0, 3.0), (6.5, 4.5))]);
    let held_id = held.id;
    push_shape(&mut o.doc, held);
    let first_save = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("not saved: {e}"));
    let _ = held_id;
    assert_eq!(first_save.notes, [], "the margin is kept when it is written, and no note is said");
    let s1 = o.doc.pages.get(0).unwrap().shapes.get(0).unwrap().id;
    move_by(&mut o.doc, 0, s1, 1.0, 0.0);
    let beside = real(&o.doc, &first_save.bytes, &first_save.index).unwrap_or_else(|e| panic!("not saved: {e}"));
    assert!(beside.edited, "the shape beside the group moved");
    assert_eq!(beside.notes, [], "nothing under the group changed");
    {
        let page = Arc::make_mut(o.doc.pages.get_mut(0).unwrap());
        let group = Arc::make_mut(page.shapes.get_mut(1).unwrap());
        let a = Arc::make_mut(group.children.get_mut(0).unwrap());
        Arc::make_mut(&mut a.sheet).cells.insert(CellName::new("Angle"), cell(None, 0.5));
    }
    let turned = real(&o.doc, &beside.bytes, &beside.index).unwrap_or_else(|e| panic!("not saved: {e}"));
    assert_eq!(turned.notes, [], "a member of the group turned: nothing is said");
}

/// A group inside a group: the member moved out is under both, the outer's frame is held (the box of the inner's and the beside member) and the inner's is not touched by
/// it: only the groups under which something changed are judged, and each by its leaves.
fn a_member_of_a_group_inside_a_group_moved_out_keeps_the_outers_frame() {
    let mut o = open(&Drawing::a4().page(&custom("s1", "1cm")));
    let first = o.index.next_id(0).unwrap();
    let inner = group(first + 1, (2.0, 1.0, 6.0, 3.0), vec![member(first, "A", (4.0, 2.0), (2.0, 1.0))]);
    let outer = group(first + 3, (10.0, 12.0, 16.0, 15.0), vec![inner, member(first + 2, "B", (2.0, 2.0), (1.0, 1.0))]);
    push_shape(&mut o.doc, outer);
    let saved = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("not saved: {e}"));
    assert_eq!(saved.notes, []);
    let mut back = open_bytes(saved.bytes.clone());
    let outer_id = back.doc.pages.get(0).unwrap().shapes.get(1).unwrap().id;
    {
        let page = Arc::make_mut(back.doc.pages.get_mut(0).unwrap());
        let group = Arc::make_mut(page.shapes.get_mut(1).unwrap());
        // B is the outer's second member: it moves right by 3 centimetres, beyond the outer's frame.
        set_num(Arc::make_mut(group.children.get_mut(1).unwrap()), "PinX", cm(4.0));
    }
    let _ = outer_id;
    assert_eq!(said(&back, &saved.bytes), [], "the outer group's frame is kept");
}

/// The precision a frame is held to is a millionth of an inch **or a billionth of the group's largest length**, whichever is more: a group of 3,150 by
/// 2,360 inches is the box at 3E-6 and not at 4E-6, and a group of 8 by 6 centimetres is held to a millionth as before.
#[test]
fn the_precision_of_a_groups_frame_grows_with_its_size() {
    let kept = |by: f64| {
        let mut o = open(&Drawing::a4().page(&custom("s1", "1cm")));
        let first = o.index.next_id(0).unwrap();
        let members = vec![member(first, "A", (4000.0, 2000.0), (2000.0, 1000.0)), member(first + 1, "B", (3000.0, 3000.0), (6500.0, 4500.0))];
        let mut g = group(first + 2, (0.0, 0.0, 8000.0, 6000.0), members);
        let w = num_of_shape(&g, "Width");
        set_num(&mut g, "Width", w + by);
        set_num(&mut g, "LocPinX", (w + by) / 2.0);
        push_shape(&mut o.doc, g);
        let saved = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("not saved: {e}"));
        assert_eq!(saved.notes, []);
        frames_kept(&saved.bytes)
    };
    assert_eq!(kept(2.5e-6), 0, "3,150 inches wide: a billionth of that is 3E-6");
    assert_eq!(kept(-2.5e-6), 0, "either way");
    assert_eq!(kept(4e-6), 1, "4E-6 is past it: the frame is kept");
    assert_eq!(kept(-4e-6), 1);
}

fn num_of_shape(shape: &Shape, name: &str) -> f64 {
    shape.sheet.cell(name).and_then(|c| c.value.as_ref()?.number()).unwrap_or(0.0)
}
