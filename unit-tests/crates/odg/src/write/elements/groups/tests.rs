use diacraft_doc::{Cell, CellExtra, CellName, RawAttrs, Sheet, Value};
use std::sync::Arc;

use super::*;

/// A box of infinite length is never the frame's, whatever its numbers.
#[test]
fn a_box_of_infinite_length_is_never_the_frames() {
    let frame = (2.0, 1.0);
    for b in [(f64::NEG_INFINITY, 0.0, 2.0, 1.0), (0.0, 0.0, f64::INFINITY, 1.0), (0.0, f64::NEG_INFINITY, 2.0, 1.0), (-1e308, 0.0, 1e308, 1.0)] {
        assert!(!is_members_box(frame, b), "{b:?}");
    }
    assert!(is_members_box(frame, (0.0, 0.0, 2.0, 1.0)));
}

/// **The walk of a page's shapes for the groups whose frame is not the box of their members stops at the room it is given** (CodeRabbit s3-05 #9): it does not grow past it.
#[test]
fn the_walk_for_the_frames_off_their_box_stops_at_its_room() {
    let mut group = diacraft_doc::Shape::new(1);
    group.kind = diacraft_doc::ShapeType::Group;
    group.children = (2..102).map(|id| Arc::new(diacraft_doc::Shape::new(id))).collect();
    let mut page = diacraft_doc::Page::new(0, "Page");
    page.shapes.push(Arc::new(group));
    let mut steps = 0;
    let found = frames_off_box(&page, &mut steps, 10);
    assert!(found.is_empty() && steps == 11, "{} found, {steps} steps for a room of 10", found.len());
    // With room, every shape is walked once.
    let mut steps = 0;
    let _ = frames_off_box(&page, &mut steps, u64::MAX);
    assert_eq!(steps, 101);
}

pub(super) fn number(v: f64) -> Cell {
    Cell::constant(Value::from_number(v).unwrap_or_else(|| Value::from_text("0")))
}

fn delta(cells: Vec<(&str, Cell)>, removed: &[&str]) -> own::Tier2Delta {
    let mut d = own::Tier2Delta::default();
    for (name, cell) in cells {
        d.cells.insert(CellName::new(name), cell);
    }
    d.removed_cells = removed.iter().map(|n| (*n).to_owned()).collect();
    d
}

pub(super) fn frame() -> Sheet {
    let mut sheet = Sheet::default();
    for name in ["PinX", "PinY", "Width", "Height", "LocPinX", "LocPinY"] {
        sheet.cells.insert(CellName::new(name), number(1.0));
    }
    sheet
}

/// A group's `Width` or `Height` that goes from a number back to the master's formula is a resize, which the members' box says. Nothing else is.
#[test]
fn a_width_or_height_gone_back_to_the_masters_formula_is_a_resize_and_no_other_frame_cell_is() {
    use diacraft_doc::FormulaSlot;
    let base = frame();
    let inherited = |v: f64| {
        let mut cell = number(v);
        cell.formula = FormulaSlot::Inherit;
        cell
    };
    assert!(!frame_cell_edited(&base, &delta(vec![("Width", inherited(2.0)), ("Height", inherited(3.0))], &[]), false, false));
    for name in ["PinX", "PinY", "LocPinX", "LocPinY", "Angle", "FlipX", "FlipY"] {
        assert!(frame_cell_edited(&base, &delta(vec![(name, inherited(0.0))], &[]), false, false), "{name}");
    }
    let mut bad = inherited(2.0);
    bad.error = Some(Arc::from("#REF!"));
    assert!(frame_cell_edited(&base, &delta(vec![("Width", bad)], &[]), false, false), "an error");
    let mut bad = inherited(2.0);
    bad.raw = RawAttrs::from_pairs([("X", "1")]);
    assert!(frame_cell_edited(&base, &delta(vec![("Width", bad)], &[]), false, false), "an attribute");
    let mut bad = inherited(2.0);
    bad.value = Some(Value::from_text("wide"));
    assert!(frame_cell_edited(&base, &delta(vec![("Width", bad)], &[]), false, false), "no number");
    assert!(
        frame_cell_edited(&Sheet::default(), &delta(vec![("Width", inherited(2.0))], &[]), false, false),
        "a cell the file's group does not have"
    );
    assert!(frame_cell_edited(&base, &delta(vec![], &["Width"]), false, false), "taken out");
}

/// A turn cell the model gained at 0 is no edit of the group's frame, and every other change of a pose cell is.
#[test]
fn a_turn_cell_gained_at_zero_is_no_frame_edit_and_any_other_change_of_a_frame_cell_is() {
    let base = frame();
    // Gained at 0, a constant and nothing else: the turn the file's group has.
    for turn in ["Angle", "FlipX", "FlipY"] {
        assert!(!frame_cell_edited(&base, &delta(vec![(turn, number(0.0))], &[]), false, false), "{turn} at 0");
    }
    assert!(!frame_cell_edited(&base, &delta(vec![("Angle", number(0.0)), ("FlipX", number(0.0)), ("FlipY", number(0.0))], &[]), false, false));
    // A cell that is no pose cell, or no change at all.
    assert!(!frame_cell_edited(&base, &delta(vec![("Comment", Cell::constant(Value::from_text("hi")))], &[]), false, false));
    assert!(!frame_cell_edited(&base, &own::Tier2Delta::default(), false, false));
    // A turn that is not 0, a value that is no number, a cell with a formula, an error, an attribute or content of its own.
    assert!(!frame_cell_edited(&base, &delta(vec![("Angle", number(0.5))], &[]), false, false), "a turn is written");
    assert!(frame_cell_edited(&base, &delta(vec![("FlipX", number(1.0))], &[]), false, false), "a flip");
    assert!(frame_cell_edited(&base, &delta(vec![("Angle", Cell::constant(Value::from_text("none")))], &[]), false, false), "no number");
    let mut with = number(0.0);
    with.formula = diacraft_doc::FormulaSlot::NoFormula;
    assert!(frame_cell_edited(&base, &delta(vec![("Angle", with)], &[]), false, false), "a formula slot");
    let mut with = number(0.0);
    with.error = Some(Arc::from("#REF!"));
    assert!(frame_cell_edited(&base, &delta(vec![("Angle", with)], &[]), false, false), "an error");
    let mut with = number(0.0);
    with.raw = RawAttrs::from_pairs([("X", "1")]);
    assert!(frame_cell_edited(&base, &delta(vec![("Angle", with)], &[]), false, false), "an attribute");
    let mut with = number(0.0);
    with.extra = Some(Arc::new(CellExtra { text: Some(Arc::from("t")), ..CellExtra::default() }));
    assert!(frame_cell_edited(&base, &delta(vec![("Angle", with)], &[]), false, false), "content");
    // A cell the file's group has too is not gained: a change of it is an edit (a formula, or a pin set as a number).
    let mut had = frame();
    had.cells.insert(CellName::new("Angle"), number(0.0));
    assert!(frame_cell_edited(&had, &delta(vec![("Angle", number(0.0))], &[]), false, false), "present in both");
    // The other pose cells at 0 are not turn cells, and a cell taken out is an edit whatever it is.
    for name in ["PinX", "LocPinX", "Width"] {
        assert!(frame_cell_edited(&base, &delta(vec![(name, number(0.0))], &[]), false, false), "{name} at 0");
    }
    // The ends of a group that is a one-dimensional shape are in its entry, which holds them whatever they are.
    for name in ["BeginX", "BeginY", "EndX", "EndY"] {
        assert!(!frame_cell_edited(&base, &delta(vec![(name, number(3.0))], &[]), false, false), "{name}");
        assert!(!frame_cell_edited(&base, &delta(Vec::new(), &[name]), false, false), "{name} taken out");
    }
    for name in ["LocPinX", "Angle", "FlipY"] {
        assert!(frame_cell_edited(&base, &delta(Vec::new(), &[name]), false, false), "{name} taken out");
    }
    assert!(!frame_cell_edited(&base, &delta(Vec::new(), &["Comment"]), false, false), "a cell of no frame taken out");
    // One cell that is an edit among the cells gained at 0 makes the change one.
    assert!(frame_cell_edited(&base, &delta(vec![("Angle", number(0.0)), ("PinX", number(0.0))], &[]), false, false));
}

/// A shape whose frame has a side below 0 takes up the length of the side, turned as it is.
#[test]
fn a_shape_with_a_side_below_0_takes_up_its_length() {
    let mut shape = diacraft_doc::Shape::new(1);
    for (name, value) in [("PinX", 5.0), ("PinY", 3.0), ("Width", -2.0), ("Height", 1.0), ("LocPinX", -1.0), ("LocPinY", 0.5)] {
        Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new(name), number(value));
    }
    let near = |a: Box4, b: Box4| [a.0 - b.0, a.1 - b.1, a.2 - b.2, a.3 - b.3].iter().all(|d| d.abs() < 1e-9);
    assert!(extent(&shape).is_some_and(|b| near(b, (4.0, 2.5, 6.0, 3.5))), "{:?}", extent(&shape));
    Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new("Angle"), number(std::f64::consts::FRAC_PI_2));
    assert!(extent(&shape).is_some_and(|b| near(b, (4.5, 2.0, 5.5, 4.0))), "{:?}", extent(&shape));
}

/// A group with words has a face whatever the sign of its sides, and one when a side holds a text: the side counts for 0, as the group is drawn.
#[test]
fn a_group_with_words_has_a_face_on_any_frame() {
    let group = |width: Cell, height: f64| {
        let mut shape = diacraft_doc::Shape::new(1);
        shape.kind = diacraft_doc::ShapeType::Group;
        let mut sheet = frame();
        sheet.cells.insert(CellName::new("Width"), width);
        sheet.cells.insert(CellName::new("Height"), number(height));
        shape.sheet = Arc::new(sheet);
        shape.text = Some(diacraft_doc::Text { parts: vec![diacraft_doc::TextPart::Chars("words".into())], ..Default::default() }.into());
        shape.children = [Arc::new(diacraft_doc::Shape::new(2))].into_iter().collect();
        shape
    };
    for (width, height) in [(2.0, 1.0), (-2.0, 1.0), (2.0, 0.0), (-2.0, -1.0), (0.0, 0.0)] {
        let face = face_of(&group(number(width), height), None);
        assert!(face.is_some_and(|face| face.words && face.path.is_none()), "{width} by {height}");
    }
    assert!(face_of(&group(Cell::constant(Value::from_text("wide")), 1.0), None).is_some_and(|face| face.words));
    assert!(face_of(&group(Cell::new(), 1.0), None).is_none(), "a side with no value");
}
