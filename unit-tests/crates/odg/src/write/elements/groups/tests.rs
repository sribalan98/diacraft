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
    assert!(!frame_cell_edited(&base, &delta(vec![("Width", inherited(2.0)), ("Height", inherited(3.0))], &[]), false));
    for name in ["PinX", "PinY", "LocPinX", "LocPinY", "Angle", "FlipX", "FlipY"] {
        assert!(frame_cell_edited(&base, &delta(vec![(name, inherited(0.0))], &[]), false), "{name}");
    }
    let mut bad = inherited(2.0);
    bad.error = Some(Arc::from("#REF!"));
    assert!(frame_cell_edited(&base, &delta(vec![("Width", bad)], &[]), false), "an error");
    let mut bad = inherited(2.0);
    bad.raw = RawAttrs::from_pairs([("X", "1")]);
    assert!(frame_cell_edited(&base, &delta(vec![("Width", bad)], &[]), false), "an attribute");
    let mut bad = inherited(2.0);
    bad.value = Some(Value::from_text("wide"));
    assert!(frame_cell_edited(&base, &delta(vec![("Width", bad)], &[]), false), "no number");
    assert!(frame_cell_edited(&Sheet::default(), &delta(vec![("Width", inherited(2.0))], &[]), false), "a cell the file's group does not have");
    assert!(frame_cell_edited(&base, &delta(vec![], &["Width"]), false), "taken out");
}

/// A turn cell the model gained at 0 is no edit of the group's frame, and every other change of a pose cell is.
#[test]
fn a_turn_cell_gained_at_zero_is_no_frame_edit_and_any_other_change_of_a_frame_cell_is() {
    let base = frame();
    // Gained at 0, a constant and nothing else: the turn the file's group has.
    for turn in ["Angle", "FlipX", "FlipY"] {
        assert!(!frame_cell_edited(&base, &delta(vec![(turn, number(0.0))], &[]), false), "{turn} at 0");
    }
    assert!(!frame_cell_edited(&base, &delta(vec![("Angle", number(0.0)), ("FlipX", number(0.0)), ("FlipY", number(0.0))], &[]), false));
    // A cell that is no pose cell, or no change at all.
    assert!(!frame_cell_edited(&base, &delta(vec![("Comment", Cell::constant(Value::from_text("hi")))], &[]), false));
    assert!(!frame_cell_edited(&base, &own::Tier2Delta::default(), false));
    // A turn that is not 0, a value that is no number, a cell with a formula, an error, an attribute or content of its own.
    assert!(!frame_cell_edited(&base, &delta(vec![("Angle", number(0.5))], &[]), false), "a turn is written");
    assert!(frame_cell_edited(&base, &delta(vec![("FlipX", number(1.0))], &[]), false), "a flip");
    assert!(frame_cell_edited(&base, &delta(vec![("Angle", Cell::constant(Value::from_text("none")))], &[]), false), "no number");
    let mut with = number(0.0);
    with.formula = diacraft_doc::FormulaSlot::NoFormula;
    assert!(frame_cell_edited(&base, &delta(vec![("Angle", with)], &[]), false), "a formula slot");
    let mut with = number(0.0);
    with.error = Some(Arc::from("#REF!"));
    assert!(frame_cell_edited(&base, &delta(vec![("Angle", with)], &[]), false), "an error");
    let mut with = number(0.0);
    with.raw = RawAttrs::from_pairs([("X", "1")]);
    assert!(frame_cell_edited(&base, &delta(vec![("Angle", with)], &[]), false), "an attribute");
    let mut with = number(0.0);
    with.extra = Some(Arc::new(CellExtra { text: Some(Arc::from("t")), ..CellExtra::default() }));
    assert!(frame_cell_edited(&base, &delta(vec![("Angle", with)], &[]), false), "content");
    // A cell the file's group has too is not gained: a change of it is an edit (a formula, or a pin set as a number).
    let mut had = frame();
    had.cells.insert(CellName::new("Angle"), number(0.0));
    assert!(frame_cell_edited(&had, &delta(vec![("Angle", number(0.0))], &[]), false), "present in both");
    // The other pose cells at 0 are not turn cells, and a cell taken out is an edit whatever it is.
    for name in ["PinX", "LocPinX", "Width", "BeginX", "BeginY", "EndX", "EndY"] {
        assert!(frame_cell_edited(&base, &delta(vec![(name, number(0.0))], &[]), false), "{name} at 0");
    }
    for name in ["LocPinX", "Angle", "FlipY"] {
        assert!(frame_cell_edited(&base, &delta(Vec::new(), &[name]), false), "{name} taken out");
    }
    assert!(!frame_cell_edited(&base, &delta(Vec::new(), &["Comment"]), false), "a cell of no frame taken out");
    // One cell that is an edit among the cells gained at 0 makes the change one.
    assert!(frame_cell_edited(&base, &delta(vec![("Angle", number(0.0)), ("PinX", number(0.0))], &[]), false));
}
