use diacraft_doc::{Cell, CellEdit, CellWrite, Connect, Shape, Value, WriteOrigin};
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};

use super::*;
use crate::draw::{drop_shape, group_shapes, move_shapes, page_mut};
use crate::stencil::find_master;

/// What a walk of two lists finds: whether they differ, and the groups it hands out, in the order it hands them.
pub(super) fn collected(old: &ShapeList, new: &ShapeList) -> (bool, Vec<Candidate>) {
    let mut found = Vec::new();
    let differs = walk(old, new, &mut Vec::new(), &mut Vec::new(), 0, &mut |c: &Candidate| found.push(c.clone()));
    (differs, found)
}

/// How many groups a refit wrote, with no file to hold a group to.
pub(super) fn refit_n(before: &Document, after: &mut Document) -> usize {
    refit_groups(before, after).unwrap().written
}

/// As [`refit_n`], within `steps` of the evaluator.
pub(super) fn refit_in(before: &Document, after: &mut Document, steps: u64) -> usize {
    refit_within(before, after, steps).written
}

fn list(shapes: &[&Arc<Shape>]) -> ShapeList {
    ShapeList::from_vec(shapes.iter().copied().map(Arc::clone).collect())
}

fn shape(id: u32) -> Arc<Shape> {
    Arc::new(Shape::new(id))
}

/// A shape with `ID` `id` whose `PinX` is `x`: another `x` is a shape that can have moved the box of its group.
fn pinned(id: u32, x: &str) -> Arc<Shape> {
    let mut sheet = diacraft_doc::Sheet::default();
    sheet.cells.insert(diacraft_doc::CellName::new("PinX"), Cell::constant(Value::from_text(x)));
    Arc::new(Shape { sheet: Arc::new(sheet), ..Shape::new(id) })
}

#[test]
fn two_lists_are_paired_by_place_and_a_shape_that_is_not_the_very_one_is_a_change() {
    let (a, b, c) = (shape(1), shape(2), shape(3));
    let before = list(&[&a, &b, &c]);
    assert!(compare(&before, &before.clone()).is_some_and(|d| d.changed.is_empty() && !d.added_or_taken));
    let b2 = shape(2);
    let after = list(&[&a, &b2, &c]);
    let d = compare(&before, &after).unwrap();
    assert_eq!((d.changed, d.added_or_taken), (vec![(1, 1)], false), "the same `ID` in the same place, another shape");
}

#[test]
fn a_list_in_another_order_pairs_by_id_and_changes_nothing() {
    let (a, b, c) = (shape(1), shape(2), shape(3));
    let d = compare(&list(&[&a, &b, &c]), &list(&[&c, &a, &b])).unwrap();
    assert_eq!((d.changed, d.added_or_taken), (Vec::new(), false), "the same shapes in another order are no change of what a group holds");
    // And one of them changed on the way: found at its place in each list.
    let b2 = shape(2);
    let d = compare(&list(&[&a, &b, &c]), &list(&[&c, &b2, &a])).unwrap();
    assert_eq!((d.changed, d.added_or_taken), (vec![(1, 1)], false));
    let d = compare(&list(&[&a, &b, &c]), &list(&[&b2, &c, &a])).unwrap();
    assert_eq!((d.changed, d.added_or_taken), (vec![(0, 1)], false), "its place in the new list and in the old");
}

#[test]
fn a_shape_added_or_taken_away_is_told_and_one_in_another_place_is_not() {
    let (a, b, c, d) = (shape(1), shape(2), shape(3), shape(4));
    let taken = compare(&list(&[&a, &b, &c]), &list(&[&a, &c])).unwrap();
    assert_eq!((taken.changed.len(), taken.added_or_taken), (0, true));
    let added = compare(&list(&[&a, &b]), &list(&[&a, &b, &d])).unwrap();
    assert_eq!((added.changed.len(), added.added_or_taken), (0, true));
    // One taken and one added: the same number, and not the same shapes.
    let swapped = compare(&list(&[&a, &b, &c]), &list(&[&a, &b, &d])).unwrap();
    assert_eq!((swapped.changed.len(), swapped.added_or_taken), (0, true));
}

#[test]
fn an_id_in_a_list_twice_pairs_nothing_for_certain() {
    let (a, a2, b) = (shape(1), shape(1), shape(2));
    assert!(compare(&list(&[&a, &b]), &list(&[&b, &a2, &a])).is_none(), "twice in the new list");
    assert!(compare(&list(&[&a, &a2, &b]), &list(&[&b, &a])).is_none(), "twice in the old list");
    // By place the pairing needs no `ID` to be single, and the place is the same.
    let b2 = shape(2);
    assert!(compare(&list(&[&a, &a2, &b]), &list(&[&a, &a2, &b2])).is_some());
}

/// A blank drawing with `n` rectangles in a row on page 1 and the group of them.
pub(super) fn grouped(n: u32) -> (Document, Vec<u32>, u32) {
    let mut doc = Document::new_blank();
    let rectangle = find_master("rectangle").unwrap();
    let ids: Vec<u32> =
        (0..n).map(|k| drop_shape(&mut doc, 1, rectangle, 1.0 + f64::from(k % 40) * 0.2, 1.0 + f64::from(k / 40)).unwrap().id).collect();
    let group = group_shapes(&mut doc, 1, &ids, 0).unwrap().id;
    (doc, ids, group)
}

/// Whether the group's frame is the box of its members in the document.
fn is_framed(doc: &Document, group: u32) -> bool {
    let at = doc.find_shape(Owner::Page(1), group).unwrap();
    let reader = Reader::new(doc);
    let count = doc.shape(&at).unwrap().children.len();
    let rect = members_box(&reader, &at, count).unwrap();
    Frame::of(&reader, &SheetRef::Shape(at)).is_the_box(&rect)
}

/// The document an edit made on a copy of `doc` and refitted, and the number of groups written.
fn edited(doc: &Document, edit: impl FnOnce(&mut Document)) -> (usize, Document) {
    let mut after = doc.clone();
    edit(&mut after);
    let written = refit_n(doc, &mut after);
    (written, after)
}

#[test]
fn a_group_whose_member_moved_is_written_and_is_the_box_of_its_members_again() {
    let (doc, ids, group) = grouped(3);
    assert!(is_framed(&doc, group));
    let (written, after) = edited(&doc, |d| {
        move_shapes(d, 1, &[ids[0]], -2.0, 1.5).unwrap();
    });
    assert_eq!(written, 1);
    assert!(is_framed(&after, group));
    // The same edit with no refit leaves the group as it was: the test of the test.
    let mut stale = doc.clone();
    move_shapes(&mut stale, 1, &[ids[0]], -2.0, 1.5).unwrap();
    assert!(!is_framed(&stale, group));
}

#[test]
fn an_edit_that_changes_no_member_writes_no_group_and_costs_no_member() {
    let (mut doc, _ids, group) = grouped(3);
    let rectangle = find_master("rectangle").unwrap();
    let other = drop_shape(&mut doc, 1, rectangle, 9.0, 9.0).unwrap().id;
    crate::tally::draw::reset();
    let (written, after) = edited(&doc, |d| {
        move_shapes(d, 1, &[other], 1.0, 1.0).unwrap();
    });
    assert_eq!((written, crate::tally::draw::refit_steps()), (0, 0));
    assert!(is_framed(&after, group));
}

/// The work counted for one member moved in a group of `n`.
fn work_of_one_move_among(n: u32) -> usize {
    let (doc, ids, _) = grouped(n);
    crate::tally::draw::reset();
    let (written, _) = edited(&doc, |d| {
        move_shapes(d, 1, &[ids[0]], -2.0, 1.5).unwrap();
    });
    assert_eq!(written, 1);
    crate::tally::draw::refit_steps()
}

#[test]
fn a_member_moved_costs_the_members_of_its_group_twice_and_one_step_for_the_group() {
    let (small, large) = (work_of_one_move_among(100), work_of_one_move_among(400));
    // The box the members had, the box they have, and the group.
    assert_eq!((small, large), (201, 801));
}

#[test]
fn a_member_moved_at_the_bottom_of_sixty_groups_in_groups_costs_two_members_and_a_group_at_each_level() {
    let (mut doc, ids, inner) = grouped(2);
    let rectangle = find_master("rectangle").unwrap();
    let mut top = inner;
    for level in 0..60 {
        let id = drop_shape(&mut doc, 1, rectangle, 1.0 + f64::from(level % 9), 7.0).unwrap().id;
        top = group_shapes(&mut doc, 1, &[top, id], 0).unwrap().id;
    }
    crate::tally::draw::reset();
    let (written, after) = edited(&doc, |d| {
        move_shapes(d, 1, &[ids[0]], -2.0, 1.5).unwrap();
    });
    assert_eq!(written, 61, "the group of the two and the sixty round it");
    assert_eq!(crate::tally::draw::refit_steps(), 61 * 5, "two members, twice, and the group, at each level");
    assert!(is_framed(&after, top));
}

#[test]
fn a_frame_that_was_not_the_box_is_left_whatever_clause_of_the_box_it_misses() {
    let (doc, ids, group) = grouped(2);
    let at = doc.find_shape(Owner::Page(1), group).unwrap();
    // The frame of the group made one cell wrong at a time: the size, and the local pin.
    for (name, wrong) in [("Width", 9.0), ("Height", 9.0), ("LocPinX", 0.1), ("LocPinY", 0.1)] {
        let mut stale = doc.clone();
        let cell = Cell::constant(Value::from_text(&wrong.to_string())).with_unit("IN");
        let write = CellWrite { addr: CellAddr::direct(name), edit: CellEdit::Cell(cell), origin: WriteOrigin::Drawing };
        stale.write_batch(vec![(SheetRef::Shape(at.clone()), write)]).unwrap();
        let (written, after) = edited(&stale, |d| {
            move_shapes(d, 1, &[ids[0]], -2.0, 1.5).unwrap();
        });
        assert_eq!(written, 0, "{name} made wrong");
        assert!(!is_framed(&after, group), "{name}");
    }
}

#[test]
fn a_formula_text_is_half_of_its_size_in_either_order_and_only_that() {
    for text in ["Width*0.5", " width * 0.5 ", "0.5*Width", "WIDTH*0.5"] {
        assert!(is_half_of(text, "Width"), "{text}");
    }
    for text in ["Width*0.25", "Width", "Height*0.5", "Width*0.5+1", "Sheet.1!Width*0.5", "GUARD(Width*0.5)", ""] {
        assert!(!is_half_of(text, "Width"), "{text}");
    }
    assert!(is_half_of("Height*0.5", "Height") && !is_half_of("Width*0.5", "Height"));
}

#[test]
fn a_tie_is_a_formula_of_the_size_of_that_group_and_no_other() {
    for text in ["Sheet.7!Width*0.5", " Sheet.7!Height*-0.25 ", "Sheet.7!Width*0"] {
        assert!(is_tie_text(text, 7), "{text}");
    }
    for text in ["Sheet.8!Width*0.5", "Sheet.7!PinX*0.5", "Sheet.7!Width*x", "Sheet.7!Width", "Sheet.7!Width*0.5+1", "Width*0.5", ""] {
        assert!(!is_tie_text(text, 7), "{text}");
    }
}

/// A chain of `depth` groups, each holding the next, whose innermost holds `inner`: the list of the page that holds the outermost.
fn chain(depth: usize, inner: &Arc<Shape>, tag: &str) -> ShapeList {
    let mut held = Arc::clone(inner);
    for level in 0..depth {
        let pin = pinned(u32::try_from(level + 1000).unwrap(), tag);
        held = Arc::new(Shape { children: list(&[&held]), ..Shape::clone(&pin) });
    }
    list(&[&held])
}

#[test]
fn a_walk_of_groups_deeper_than_the_model_allows_stops_where_the_model_does() {
    let (old_inner, new_inner) = (pinned(1, "1"), pinned(1, "2"));
    let (old, new) = (chain(MAX_SHAPE_DEPTH + 40, &old_inner, "1"), chain(MAX_SHAPE_DEPTH + 40, &new_inner, "2"));
    let (differs, found) = collected(&old, &new);
    assert!(differs);
    // The groups no deeper than the model allows are found, and no group below them.
    assert_eq!(found.len(), MAX_SHAPE_DEPTH);
    assert!(found.iter().all(|c| c.now.len() <= MAX_SHAPE_DEPTH));
}

#[test]
fn the_groups_a_walk_finds_are_the_ones_on_the_way_to_a_changed_member_innermost_first() {
    let (old_leaf, new_leaf) = (pinned(1, "1"), pinned(1, "2"));
    let (old, new) = (chain(3, &old_leaf, "1"), chain(3, &new_leaf, "1"));
    let (differs, found) = collected(&old, &new);
    assert!(differs);
    let paths: Vec<Vec<u32>> = found.iter().map(|c| c.now.clone()).collect();
    assert_eq!(paths, [vec![0, 0, 0], vec![0, 0], vec![0]], "the group of the leaf, then the ones round it");
    assert!(found.iter().all(|c| c.was == c.now));
    // A walk of lists that are the same finds nothing and says so.
    let (differs, none) = collected(&old, &old.clone());
    assert!(!differs && none.is_empty());
}

#[test]
fn a_walk_hands_out_each_group_as_it_finds_it_and_keeps_none() {
    // A thousand groups on a page, each with a changed member: each is handed out once, in the order of the page, and the walk holds no list of them.
    let groups = |pin: &str| {
        let each = (0..1_000_u32).map(|k| {
            let leaf = pinned(1, pin);
            Arc::new(Shape { children: list(&[&leaf]), ..Shape::new(k + 1) })
        });
        ShapeList::from_vec(each.collect())
    };
    let (old, new) = (groups("1"), groups("2"));
    let mut seen = 0_usize;
    let mut last = None;
    let differs = walk(&old, &new, &mut Vec::new(), &mut Vec::new(), 0, &mut |c: &Candidate| {
        seen += 1;
        last = Some(c.now.clone());
    });
    assert!(differs);
    assert_eq!((seen, last), (1_000, Some(vec![999])));
}

#[test]
fn a_group_whose_members_have_an_id_twice_is_left_and_nothing_fails() {
    // A hostile file can hold two shapes of one `ID` in a group: they are paired by nothing, the group is a candidate and is left as it was.
    let (a, a2, b) = (shape(1), shape(1), shape(2));
    let group = |members: &[&Arc<Shape>]| Arc::new(Shape { children: list(members), ..Shape::new(9) });
    let (old, new) = (list(&[&group(&[&a, &a2])]), list(&[&group(&[&b, &a, &a2])]));
    let (differs, found) = collected(&old, &new);
    assert!(differs);
    assert_eq!(found.len(), 1);
}
/// A leaf of 2 by 2 inches at `x` in its group's frame, 1 up.
pub(super) fn leaf(id: u32, x: &str) -> ShapeBuilder {
    ShapeBuilder::new(id)
        .cell_u("PinX", x, "IN")
        .cell_u("PinY", "1", "IN")
        .cell_u("Width", "2", "IN")
        .cell_u("Height", "2", "IN")
        .formula("LocPinX", "Width*0.5", "1")
        .formula("LocPinY", "Height*0.5", "1")
}

/// A group 4 by 2 inches with its pin at (`x`, `y`) in its parent's frame: the box of two leaves at 1 and 3, or of a group like it.
pub(super) fn group(id: u32, x: &str, y: &str) -> ShapeBuilder {
    ShapeBuilder::new(id)
        .group()
        .cell_u("PinX", x, "IN")
        .cell_u("PinY", y, "IN")
        .cell_u("Width", "4", "IN")
        .cell_u("Height", "2", "IN")
        .formula("LocPinX", "Width*0.5", "2")
        .formula("LocPinY", "Height*0.5", "1")
}

/// A connector with its four end cells, which a `Connect` row glues.
pub(super) fn wire(id: u32) -> ShapeBuilder {
    ShapeBuilder::new(id).cell_u("BeginX", "0", "IN").cell_u("BeginY", "0", "IN").cell_u("EndX", "1", "IN").cell_u("EndY", "1", "IN")
}

/// The cell `name` of the shape `id` of page 1 made `cell`.
fn put(doc: &mut Document, id: u32, name: &str, cell: Cell) {
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    let write = CellWrite { addr: CellAddr::direct(name), edit: CellEdit::Cell(cell), origin: WriteOrigin::Drawing };
    doc.write_batch(vec![(SheetRef::Shape(at), write)]).unwrap();
}

fn constant(v: &str) -> Cell {
    Cell::constant(Value::from_text(v)).with_unit("IN")
}

fn formula(f: &str, v: &str) -> Cell {
    Cell::with_formula(f, Some(Value::from_text(v))).with_unit("IN")
}

#[test]
fn a_member_given_a_new_colour_refits_nothing_and_no_box_is_read() {
    let (doc, ids, group) = grouped(3);
    crate::tally::draw::reset();
    let (written, after) = edited(&doc, |d| put(d, ids[0], "FillForegnd", constant("5")));
    assert_eq!((written, crate::tally::draw::refit_steps()), (0, 0), "a cell that gives no box is no reason to read the boxes");
    assert!(is_framed(&after, group));
    // The same member with a cell that gives its box is a reason.
    let (written, _) = edited(&doc, |d| put(d, ids[0], "Width", constant("2")));
    assert_eq!(written, 1);
}

#[test]
fn a_shape_might_move_its_box_by_each_cell_that_gives_it_by_its_geometry_and_by_being_another_shape() {
    let base = pinned(1, "1");
    let with = |name: &str, v: &str| {
        let mut sheet = (*base.sheet).clone();
        sheet.cells.insert(diacraft_doc::CellName::new(name), constant(v));
        Shape { sheet: Arc::new(sheet), ..Shape::clone(&base) }
    };
    assert!(!might_move(&base, &Shape::clone(&base)), "the same sheet");
    assert!(!might_move(&base, &pinned(1, "1")), "another sheet with the same cells");
    assert!(might_move(&base, &pinned(1, "2")));
    for name in BOX_CELLS {
        assert!(might_move(&base, &with(name, "7")), "{name}");
    }
    assert!(!might_move(&base, &with("FillForegnd", "7")), "a colour is no box");
    assert!(might_move(&base, &Shape { del: true, ..Shape::clone(&base) }));
    assert!(might_move(&base, &Shape { master: Some(3), ..Shape::clone(&base) }));
    assert!(might_move(&base, &Shape { master_shape: Some(3), ..Shape::clone(&base) }));
    // The rows of a geometry section give a line's box: another section, or one that holds another cell.
    let section = |x: &str| {
        let mut section = diacraft_doc::Section::new("Geometry", Some(0));
        section.cells.insert(diacraft_doc::CellName::new("NoFill"), constant(x));
        Arc::new(section)
    };
    let shaped = |sections: Vec<Arc<diacraft_doc::Section>>| {
        let mut sheet = (*base.sheet).clone();
        sheet.sections = sections;
        Shape { sheet: Arc::new(sheet), ..Shape::clone(&base) }
    };
    assert!(!might_move(&shaped(vec![section("0")]), &shaped(vec![section("0")])), "the same section, another allocation");
    assert!(might_move(&shaped(vec![section("0")]), &shaped(vec![section("1")])));
    assert!(might_move(&shaped(vec![section("0")]), &shaped(vec![])), "a section taken away");
    let other = {
        let mut section = diacraft_doc::Section::new("Fill", None);
        section.cells.insert(diacraft_doc::CellName::new("NoFill"), constant("1"));
        Arc::new(section)
    };
    assert!(
        !might_move(&shaped(vec![other.clone()]), &shaped(vec![Arc::new(diacraft_doc::Section::new("Fill", None))])),
        "a section that is no geometry is no box"
    );
}

#[test]
fn a_group_with_a_formula_in_its_size_or_pin_or_a_local_pin_that_is_not_half_is_left_and_one_with_a_constant_local_pin_is_refitted() {
    let (doc, ids, group) = grouped(2);
    let move_a_member = |d: &mut Document| {
        move_shapes(d, 1, &[ids[0]], -2.0, 1.5).unwrap();
    };
    let (_, framed) = edited(&doc, move_a_member);
    let frame_of = |d: &Document, name: &str| {
        let at = d.find_shape(Owner::Page(1), group).unwrap();
        Reader::new(d).number(&SheetRef::Shape(at), name)
    };
    for name in ["Width", "Height", "PinX", "PinY"] {
        let mut held = doc.clone();
        let value = frame_of(&doc, name).to_string();
        put(&mut held, group, name, formula(&value, &value));
        let (written, after) = edited(&held, move_a_member);
        assert_eq!(written, 0, "a formula in {name}");
        assert_eq!(frame_of(&after, name), frame_of(&doc, name), "{name} is left as it was");
    }
    for (name, text) in [("LocPinX", "Width*0.25"), ("LocPinY", "Height"), ("LocPinX", "GUARD(Width*0.5)")] {
        let mut held = doc.clone();
        let value = frame_of(&doc, name).to_string();
        put(&mut held, group, name, formula(text, &value));
        let (written, _) = edited(&held, move_a_member);
        assert_eq!(written, 0, "{name} = {text}");
    }
    // A local pin that is a constant at the middle: it is written with the rest, and stays a constant.
    let mut held = doc.clone();
    for name in ["LocPinX", "LocPinY"] {
        let value = frame_of(&doc, name).to_string();
        put(&mut held, group, name, constant(&value));
    }
    let (written, after) = edited(&held, move_a_member);
    assert_eq!(written, 1);
    assert!(is_framed(&after, group));
    let at = after.find_shape(Owner::Page(1), group).unwrap();
    assert!(after.shape(&at).unwrap().sheet.cell("LocPinX").unwrap().formula.text().is_none(), "a constant stays one");
    assert!((frame_of(&after, "LocPinX") - frame_of(&framed, "LocPinX")).abs() < 1.0e-8);
}

#[test]
fn a_member_whose_pin_is_a_formula_that_is_no_tie_to_the_group_keeps_the_group_as_it_is_and_a_tie_does_not() {
    let (doc, ids, group) = grouped(2);
    // The members of `grouped` are ties to the group; a formula that is a tie to another shape's size is none.
    let number = |name: &str| {
        let at = doc.find_shape(Owner::Page(1), ids[1]).unwrap();
        Reader::new(&doc).number(&SheetRef::Shape(at), name).to_string()
    };
    for (text, written) in
        [(format!("Sheet.{group}!Width*0.5"), 1), (format!("Sheet.{}!Width*0.5", group + 1), 0), ("1.25".to_owned(), 0), ("GUARD(1)".to_owned(), 0)]
    {
        for name in ["PinX", "PinY"] {
            let mut held = doc.clone();
            // The pin cell with the formula the case gives it and the number it had.
            put(&mut held, ids[1], name, formula(&text, &number(name)));
            let (done, _) = edited(&held, |d| {
                move_shapes(d, 1, &[ids[0]], -2.0, 1.5).unwrap();
            });
            assert_eq!(done, written, "{name} = {text}");
        }
    }
}

#[test]
fn a_connector_member_with_an_end_that_is_not_glued_and_has_a_formula_keeps_the_group_as_it_is_and_a_glued_one_does_not() {
    let build = |glued_begin: bool, formula_on: &str| {
        let mut wire = wire(30).cell_u("BeginX", "1", "IN");
        if !formula_on.is_empty() {
            wire = wire.formula(formula_on, "1", "1");
        }
        let page = PageBuilder::new().shape(group(20, "5", "5").child(leaf(21, "1")).child(leaf(22, "3")).child(wire));
        let mut doc = DocBuilder::new().page(1, page).build();
        if glued_begin {
            let row = Connect { from_sheet: 30, from_cell: Some(Arc::from("BeginX")), to_sheet: 21, ..Connect::default() };
            page_mut(&mut doc, 1).unwrap().connects = diacraft_doc::Connects::from_vec(vec![row]);
        }
        doc
    };
    for (glued, on, written) in
        [(false, "", 1), (false, "BeginX", 0), (false, "BeginY", 0), (false, "EndX", 0), (true, "BeginX", 1), (true, "BeginY", 1), (true, "EndX", 0)]
    {
        let doc = build(glued, on);
        let (done, _) = edited(&doc, |d| put(d, 21, "PinX", constant("-1")));
        assert_eq!(done, written, "glued at the begin: {glued}, formula in {on}");
    }
}

#[test]
fn a_member_box_that_is_past_the_most_a_coordinate_may_be_leaves_the_group_and_the_edit_alone() {
    let (doc, ids, group) = grouped(2);
    // Either member, far to the left or to the right: the one on the right leaves the origin of the box where it was, and only the size would be past the most.
    for (member, far) in [(0, "5000000"), (0, "-5000000"), (1, "5000000"), (1, "-5000000")] {
        let (written, after) = edited(&doc, |d| put(d, ids[member], "PinX", constant(far)));
        assert_eq!(written, 0, "member {member} at {far}");
        assert!(!is_framed(&after, group), "the frame is as it was, and the edit stands");
    }
}

#[test]
fn the_glued_ends_of_a_page_are_the_begin_and_end_cells_of_its_connect_rows_counted_once() {
    let mut doc = Document::new_blank();
    let row = |from: u32, cell: Option<&str>| Connect { from_sheet: from, from_cell: cell.map(Arc::from), to_sheet: 1, ..Connect::default() };
    page_mut(&mut doc, 1).unwrap().connects = diacraft_doc::Connects::from_vec(vec![
        row(5, Some("BeginX")),
        row(5, Some("BeginY")),
        row(6, Some("EndY")),
        row(7, Some("Width")),
        row(8, None),
    ]);
    let (ends, rows) = glued_on(&doc, 1);
    assert_eq!(rows, 5);
    assert_eq!(ends, HashSet::from([(5, false), (6, true)]));
    assert_eq!(glued_on(&doc, 99), (HashSet::new(), 0), "a page that is not there");
}
