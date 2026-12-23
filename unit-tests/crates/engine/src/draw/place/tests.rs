use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Connect, Connects, Owner, Shape, ShapeList, Value};

use super::*;
use crate::draw::page_mut;

fn cells(shape: &mut Shape, list: &[(&str, &str)]) {
    let mut sheet = diacraft_doc::Sheet::default();
    for (name, value) in list {
        sheet.cells.insert(CellName::new(name), Cell::constant(Value::from_text(value)).with_unit("IN"));
    }
    shape.sheet = Arc::new(sheet);
}

/// A box 2 by 1 with its local pin at the corner and its pin at (`x`, `y`).
fn plain(id: u32, x: f64, y: f64) -> Shape {
    let mut shape = Shape::new(id);
    cells(&mut shape, &[("PinX", &x.to_string()), ("PinY", &y.to_string()), ("Width", "2"), ("Height", "1"), ("LocPinX", "0"), ("LocPinY", "0")]);
    shape
}

/// A line from (0, 0) to (2, 0) with its pin where its ends put it.
fn line(id: u32) -> Shape {
    let mut line = Shape::new(id);
    cells(&mut line, &[("BeginX", "0"), ("BeginY", "0"), ("EndX", "2"), ("EndY", "0"), ("PinX", "1"), ("PinY", "0")]);
    line
}

fn doc_of(shapes: Vec<Shape>) -> Document {
    let mut doc = Document::new_blank();
    page_mut(&mut doc, 1).unwrap().shapes = ShapeList::from_vec(shapes.into_iter().map(Arc::new).collect());
    doc
}

/// Where the pin of shape `id` is on the page.
fn pin_of(doc: &Document, id: u32) -> P {
    let reader = Reader::new(doc);
    let at = doc.find_shape(Owner::Page(1), id).unwrap();
    let sheet = SheetRef::Shape(at.clone());
    reader.parent_to_page(&at, (reader.number(&sheet, "PinX"), reader.number(&sheet, "PinY")))
}

fn number(doc: &Document, id: u32, name: &str) -> f64 {
    Reader::new(doc).number(&SheetRef::Shape(doc.find_shape(Owner::Page(1), id).unwrap()), name)
}

fn counters_reset() {
    crate::tally::draw::reset();
}

#[test]
fn nothing_given_a_number_that_is_not_one_or_one_too_big_is_refused_and_nothing_changes() {
    let mut doc = doc_of(vec![plain(1, 1.0, 1.0)]);
    let before = doc.clone();
    for (x, y) in [(None, None), (Some(f64::NAN), None), (None, Some(f64::INFINITY)), (Some(f64::NEG_INFINITY), Some(1.0)), (Some(1.0e300), None)] {
        let err = place_shapes(&mut doc, 1, &[1], x, y).unwrap_err();
        assert!(err.bad_params, "{x:?} {y:?}: {err:?}");
        assert_eq!(doc, before, "{x:?} {y:?}");
    }
    // The same bound as `shape.move`'s: a million units of the page.
    assert!(place_shapes(&mut doc, 1, &[1], Some(1.0e6 + 1.0), None).is_err());
    assert_eq!(place_shapes(&mut doc, 1, &[1], Some(1.0e6), None).unwrap().moved, 1);
    // A shape not on the page, or a page that is not there, is refused, with the shapes that are.
    let before = doc.clone();
    let err = place_shapes(&mut doc, 1, &[1, 99], Some(2.0), None).unwrap_err();
    assert!(err.bad_params && err.message.contains("no shape 99"), "{err:?}");
    assert_eq!(doc, before);
    assert!(place_shapes(&mut doc, 7, &[1], Some(2.0), None).is_err());
}

#[test]
fn a_shape_that_is_there_already_is_not_counted_and_not_written() {
    let mut doc = doc_of(vec![plain(1, 4.0, 1.0), plain(2, 3.0, 2.0)]);
    assert_eq!(place_shapes(&mut doc, 1, &[1, 2], Some(4.0), None).unwrap().moved, 1, "shape 1 is at x = 4 already");
    let again = doc.clone();
    assert_eq!(place_shapes(&mut doc, 1, &[1, 2], Some(4.0), None).unwrap().moved, 0);
    assert_eq!(doc, again, "nothing is written when nothing moves");
    assert_eq!(pin_of(&doc, 2), (4.0, 2.0), "and y is where it was");
}

#[test]
fn the_place_of_4096_shapes_on_a_page_of_20000_is_one_walk_with_no_search_and_one_pose_each() {
    // Counted, not timed: the shapes are found by one walk of the page, none is looked for from the top by its `ID`, and each pose is read once.
    let n = 20_000_u32;
    let mut doc = doc_of((1..=n).map(|id| plain(id, f64::from(id % 7), f64::from(id % 11))).collect());
    let ids: Vec<u32> = (1..=4_096).collect();
    counters_reset();
    let moved = place_shapes(&mut doc, 1, &ids, Some(50.0), None).unwrap().moved;
    assert_eq!(moved, ids.len());
    assert_eq!(crate::tally::draw::nodes_walked(), n as usize, "one visit to each shape of the page");
    assert_eq!(crate::tally::draw::finds(), 0, "no search from the top of the page for a shape");
    assert_eq!(crate::tally::draw::poses_read(), ids.len(), "the pose of each shape named, once");
    assert!(ids.iter().all(|id| pin_of(&doc, *id).0 == 50.0));
    assert_eq!(pin_of(&doc, 5), (50.0, 5.0), "y is where it was");
    assert_eq!(pin_of(&doc, 4_097), (f64::from(4_097 % 7), f64::from(4_097 % 11)), "a shape not named is where it was");
}

#[test]
fn four_thousand_shapes_in_the_deepest_of_a_chain_of_150_groups_read_each_group_once() {
    // The worst case for the frames: every shape has 150 groups above it, and carrying each through all 150 reads 150 poses for each of 4,096
    // shapes. The groups are read once for all the shapes in them.
    let (depth, leaves) = (150_u32, 4_096_u32);
    let mut inner: Vec<Shape> = (0..leaves).map(|i| plain(1_000 + i, 1.0, 1.0)).collect();
    for level in (1..=depth).rev() {
        let mut group = plain(level, 0.5, 0.25);
        group.children = ShapeList::from_vec(inner.into_iter().map(Arc::new).collect());
        inner = vec![group];
    }
    let mut doc = doc_of(inner);
    let ids: Vec<u32> = (0..leaves).map(|i| 1_000 + i).collect();
    counters_reset();
    let moved = place_shapes(&mut doc, 1, &ids, Some(200.0), Some(100.0)).unwrap().moved;
    assert_eq!(moved, ids.len());
    assert_eq!(crate::tally::draw::poses_read(), ids.len() + depth as usize, "each leaf once and each group once");
    assert_eq!(crate::tally::draw::finds(), 0);
    // The groups shift their members by (0.5, 0.25) each, 150 of them: the pin is on the page where it was asked to be.
    for id in [1_000, 2_048, 5_095] {
        let (x, y) = pin_of(&doc, id);
        assert!((x - 200.0).abs() < 1e-9 && (y - 100.0).abs() < 1e-9, "{id}: {x} {y}");
    }
}

#[test]
fn the_ends_glued_are_found_with_one_pass_over_the_connect_rows_whatever_the_number_of_lines_named() {
    // 4,096 lines with nothing glued and 40,000 rows of connectors between other shapes: each row is read once, and not once for each line.
    let lines = 4_096_u32;
    let mut shapes: Vec<Shape> = (1..=lines).map(line).collect();
    shapes.push(plain(60_000, 1.0, 1.0));
    let mut doc = doc_of(shapes);
    let rows: Vec<Connect> = (0..40_000_u32)
        .map(|i| Connect { from_sheet: 70_000 + i, from_cell: Some(Arc::from("BeginX")), to_sheet: 60_000, ..Connect::default() })
        .collect();
    let n = rows.len();
    page_mut(&mut doc, 1).unwrap().connects = Connects::from_vec(rows);
    let ids: Vec<u32> = (1..=lines).collect();
    counters_reset();
    let moved = place_shapes(&mut doc, 1, &ids, None, Some(3.0)).unwrap().moved;
    assert_eq!(moved, ids.len());
    assert_eq!(crate::tally::draw::connect_rows_read(), n, "one pass over the {n} rows");
    assert_eq!((number(&doc, 7, "BeginY"), number(&doc, 7, "EndY")), (3.0, 3.0), "both ends of a free line moved");
    assert_eq!((number(&doc, 7, "BeginX"), number(&doc, 7, "EndX")), (0.0, 2.0), "and x was left alone");
}

#[test]
fn a_glued_end_stays_and_a_line_with_both_ends_glued_is_not_counted() {
    let mut doc = doc_of(vec![line(1), line(2), plain(9, 5.0, 5.0)]);
    let glue = |from: u32, cell: &str| Connect { from_sheet: from, from_cell: Some(Arc::from(cell)), to_sheet: 9, ..Connect::default() };
    page_mut(&mut doc, 1).unwrap().connects = Connects::from_vec(vec![glue(1, "BeginX"), glue(2, "BeginX"), glue(2, "EndX")]);
    let moved = place_shapes(&mut doc, 1, &[1, 2], Some(10.0), None).unwrap().moved;
    assert_eq!(moved, 1, "line 2 has both ends glued and nothing of its own to move");
    assert_eq!(
        (number(&doc, 1, "BeginX"), number(&doc, 1, "EndX")),
        (0.0, 11.0),
        "the begin is glued and stays; the end goes the distance of the pin"
    );
    assert_eq!((number(&doc, 2, "BeginX"), number(&doc, 2, "EndX")), (0.0, 2.0));
}

#[test]
fn only_shapes_a_connector_can_follow_are_handed_to_the_routing() {
    // 4,097 plain shapes, the last of which a connector (not on the page: a row alone) is glued to.
    let mut doc = doc_of((1..=4_097).map(|id| plain(id, 1.0, 1.0)).collect());
    page_mut(&mut doc, 1).unwrap().connects =
        Connects::from_vec(vec![Connect { from_sheet: 90_000, from_cell: Some(Arc::from("BeginX")), to_sheet: 4_097, ..Connect::default() }]);
    counters_reset();
    let ids: Vec<u32> = (1..=4_097).collect();
    assert_eq!(place_shapes(&mut doc, 1, &ids, Some(5.0), None).unwrap().moved, 4_097);
    // The routing looks up the shape glued to (and, for a connector that is there, the connector): a handful, and not one for each shape named.
    assert!(crate::tally::draw::finds() <= 8, "searches from the top of the page: {}", crate::tally::draw::finds());
}

/// A group at (`x`, `y`) of its parent, turned by `angle` radians, holding `members`.
fn group_of(id: u32, (x, y): P, angle: &str, members: Vec<Shape>) -> Shape {
    let mut group = Shape::new(id);
    cells(
        &mut group,
        &[
            ("PinX", &x.to_string()),
            ("PinY", &y.to_string()),
            ("Width", "4"),
            ("Height", "2"),
            ("LocPinX", "1"),
            ("LocPinY", "0.5"),
            ("Angle", angle),
        ],
    );
    group.children = ShapeList::from_vec(members.into_iter().map(Arc::new).collect());
    group
}

fn near(a: P, b: P) -> bool {
    (a.0 - b.0).abs() < 1.0e-9 && (a.1 - b.1).abs() < 1.0e-9
}

#[test]
fn a_member_named_with_its_group_and_every_group_above_it_ends_at_the_place_and_is_not_moved_twice() {
    // Group 1 holds member 2 and group 3, which holds member 4; the groups are turned (a quarter turn and 30 degrees), so a distance on the page is
    // not one in the frames below. Named together, in any order, every pin is at the place on the page: the group goes first, and what a member
    // is moved by is what is left once the group has taken it along.
    let build = || {
        let inner = group_of(3, (2.0, 1.0), "0.5235987755983", vec![plain(4, 0.5, 0.25)]);
        doc_of(vec![group_of(1, (6.0, 5.0), "1.5707963267949", vec![plain(2, 1.0, 1.0), inner])])
    };
    for ids in [[1, 2, 3, 4], [4, 3, 2, 1], [2, 4, 1, 3]] {
        let mut doc = build();
        let placed = place_shapes(&mut doc, 1, &ids, Some(10.0), Some(8.0)).unwrap();
        assert_eq!(placed, Placed { moved: 4, unplaced: 0, ..Placed::default() }, "{ids:?}");
        for id in ids {
            assert!(near(pin_of(&doc, id), (10.0, 8.0)), "{ids:?}: shape {id} is at {:?}", pin_of(&doc, id));
        }
    }
    // x alone, for the member and its group: both at that x on the page, each keeping the y it had.
    let mut doc = build();
    let before: Vec<P> = (1..=4).map(|id| pin_of(&doc, id)).collect();
    assert_eq!(place_shapes(&mut doc, 1, &[1, 2, 3, 4], Some(10.0), None).unwrap().moved, 4);
    for (id, was) in (1..=4).zip(&before) {
        assert!(near(pin_of(&doc, id), (10.0, was.1)), "shape {id} from {was:?} is at {:?}", pin_of(&doc, id));
    }
    // The member alone is placed as it was: the group is not moved by being above it.
    let mut doc = build();
    let group = pin_of(&doc, 1);
    place_shapes(&mut doc, 1, &[2], Some(10.0), Some(8.0)).unwrap();
    assert!(near(pin_of(&doc, 2), (10.0, 8.0)) && near(pin_of(&doc, 1), group));
}

#[test]
fn a_top_level_pin_is_the_number_asked_for_to_the_last_digit() {
    // `1.0 + (0.3 - 1.0)` is `0.30000000000000004`: the place is written, not worked out from the old pin. Three-decimal pairs, as a window sends.
    let mut doc = doc_of(vec![plain(1, 1.0, 1.0)]);
    place_shapes(&mut doc, 1, &[1], Some(0.3), Some(0.7)).unwrap();
    assert_eq!((number(&doc, 1, "PinX"), number(&doc, 1, "PinY")), (0.3, 0.7));
    let mut inexact = 0;
    for i in 0..1_000_u32 {
        let (was, to) = (f64::from(i) / 1_000.0, f64::from((i * 7 + 13) % 1_000) / 1_000.0);
        let mut doc = doc_of(vec![plain(1, was, 2.0)]);
        place_shapes(&mut doc, 1, &[1], Some(to), None).unwrap();
        inexact += usize::from(number(&doc, 1, "PinX") != to && (was - to).abs() > 1.0e-9);
        assert_eq!(number(&doc, 1, "PinY"), 2.0);
    }
    assert_eq!(inexact, 0, "every place is the number asked for");
}

#[test]
fn a_shape_with_no_place_to_move_from_or_to_is_left_and_counted_and_the_others_are_placed() {
    // Group 10 and the group 11 in it have pins and local pins of 1.7e308 (each cell a finite number): the member's place on the page overflows, so
    // there is no place to move it from. Line 20 has its ends a trillion units out and its pin near the origin: moving it by the distance of its pin would write a cell past the page's reach.
    let huge = [("PinX", "1.7e308"), ("PinY", "0"), ("Width", "1"), ("Height", "1"), ("LocPinX", "-1.7e308"), ("LocPinY", "0")];
    let mut inner = group_of(11, (0.0, 0.0), "0", vec![plain(12, 1.0, 1.0)]);
    cells(&mut inner, &huge);
    let mut outer = group_of(10, (0.0, 0.0), "0", vec![inner]);
    cells(&mut outer, &huge);
    let mut far = line(20);
    cells(&mut far, &[("BeginX", "1.0e12"), ("BeginY", "0"), ("EndX", "1.0e12"), ("EndY", "1"), ("PinX", "1"), ("PinY", "0.5")]);
    let mut doc = doc_of(vec![plain(1, 1.0, 1.0), outer, far]);
    let placed = place_shapes(&mut doc, 1, &[1, 12, 20], Some(3.0), None).unwrap();
    assert_eq!(
        placed,
        Placed { moved: 1, unplaced: 2, ..Placed::default() },
        "the shape that can be placed is, and the call is not refused for the others"
    );
    assert_eq!(number(&doc, 1, "PinX"), 3.0);
    assert_eq!(number(&doc, 12, "PinX"), 1.0, "the member is as it was");
    assert_eq!(number(&doc, 20, "BeginX"), 1.0e12, "and so is the line");
    // Nothing but such shapes: the answer says so, and the document is not touched.
    let before = doc.clone();
    assert_eq!(place_shapes(&mut doc, 1, &[12, 20], Some(3.0), None).unwrap(), Placed { moved: 0, unplaced: 2, ..Placed::default() });
    assert_eq!(doc, before);
}

#[test]
fn a_chain_of_190_nested_groups_that_are_all_named_over_20000_shapes_is_one_walk_for_the_groups_and_one_subtree_for_the_routing() {
    // The worst case for finding the groups that hold a shape a connector is glued to: every group of the chain holds the connected shape, and every
    // group is named. A walk of the subtree of each group is 190 times 20,000 shapes; one walk of the page that passes the answer up is 20,000.
    let (depth, leaves) = (190_u32, 20_000_u32);
    let build = |connect: bool| {
        let mut inner: Vec<Shape> = (0..leaves).map(|i| plain(1_000 + i, 1.0, 1.0)).collect();
        for level in (1..=depth).rev() {
            let mut group = plain(level, 0.5, 0.25);
            group.children = ShapeList::from_vec(inner.into_iter().map(Arc::new).collect());
            inner = vec![group];
        }
        let mut doc = doc_of(inner);
        if connect {
            // A connector (not on the page) is glued to the last leaf, the deepest and the last in the page.
            page_mut(&mut doc, 1).unwrap().connects = Connects::from_vec(vec![Connect {
                from_sheet: 90_000,
                from_cell: Some(Arc::from("BeginX")),
                to_sheet: 1_000 + leaves - 1,
                ..Connect::default()
            }]);
        }
        doc
    };
    let total = (depth + leaves) as usize;
    let ids: Vec<u32> = (1..=depth).collect();
    let reset = || {
        counters_reset();
    };
    let subtree_nodes = || crate::tally::draw::subtree_nodes();
    // No connector on the page: no walk to find the groups that hold one, and no subtree walked.
    let mut doc = build(false);
    reset();
    assert_eq!(place_shapes(&mut doc, 1, &ids, Some(7.0), None).unwrap().moved, depth as usize);
    assert_eq!((crate::tally::draw::nodes_walked(), subtree_nodes()), (total, 0));
    // A connector glued to the deepest shape: one more walk of the page, and one subtree (the outermost group's, which is the others') for the routing.
    let mut doc = build(true);
    reset();
    diacraft_doc::work::reset();
    assert_eq!(place_shapes(&mut doc, 1, &ids, Some(7.0), None).unwrap().moved, depth as usize);
    // The settling walks the page twice more: once for the shape handed to it (the outermost group), and once for the connector glued to the leaf and
    // the leaf (the connector is not on the page, so that walk goes to the end).
    assert_eq!(
        crate::tally::draw::nodes_walked(),
        4 * total,
        "the page is walked to find the shapes and once more to find the groups that hold a connected one, and twice by the settling"
    );
    assert!(diacraft_doc::work::finds_visited() <= 2 * total as u64, "the searches by `ID` left: {}", diacraft_doc::work::finds_visited());
    assert!(subtree_nodes() <= total, "one subtree of the page for the whole chain of groups: {}", subtree_nodes());
    for id in [1, 2, 100, depth] {
        assert!(near(pin_of(&doc, id), (7.0, pin_of(&doc, id).1)), "group {id} is at the place: {:?}", pin_of(&doc, id));
    }
}
