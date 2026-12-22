use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Connect, Connects, Shape, ShapeList, Sheet};

use super::*;
use crate::draw::layers::{self, Layer, Settings, add_layer, set_layer};
use crate::draw::page_mut;

fn number(sheet: &mut Sheet, name: &str, value: f64) {
    sheet.cells.insert(CellName::new(name), Cell::constant(Value::from_number(value).unwrap()));
}

/// A shape whose box is `w` by `h` with its lower left corner at (`x`, `y`) in its parent's frame, with the cells `cells` as well.
fn boxed(id: u32, (x, y, w, h): (f64, f64, f64, f64), cells: &[(&str, f64)]) -> Shape {
    let mut sheet = Sheet::default();
    for (name, value) in [("PinX", x + w / 2.0), ("PinY", y + h / 2.0), ("Width", w), ("Height", h), ("LocPinX", w / 2.0), ("LocPinY", h / 2.0)] {
        number(&mut sheet, name, value);
    }
    for (name, value) in cells {
        number(&mut sheet, name, *value);
    }
    Shape { sheet: Arc::new(sheet), ..Shape::new(id) }
}

fn group(id: u32, (x, y, w, h): (f64, f64, f64, f64), objtype: f64, members: Vec<Shape>) -> Shape {
    // A group's frame has its local pin at its lower left corner, so that a member's own place is its place inside the group.
    let mut g = boxed(id, (x, y, w, h), &[("ObjType", objtype), ("LocPinX", 0.0), ("LocPinY", 0.0), ("PinX", x), ("PinY", y)]);
    g.children = ShapeList::from_vec(members.into_iter().map(Arc::new).collect());
    g
}

fn doc_of(shapes: Vec<Shape>) -> Document {
    let mut doc = Document::new_blank();
    let page = page_mut(&mut doc, 1).unwrap();
    for shape in shapes {
        page.shapes.push(Arc::new(shape));
    }
    doc
}

fn at(index: u32) -> ShapeRef {
    ShapeRef { owner: Owner::Page(1), path: vec![index] }
}

fn found(doc: &Document, top: u32, glued: &[u32]) -> Vec<u32> {
    let reader = Reader::new(doc);
    let layers = HiddenLayers::of(doc, Owner::Page(1));
    let glued: HashSet<u32> = glued.iter().copied().collect();
    let mut budget = 1_000;
    obstacles_of(&reader, &at(top), &layers, &|id| glued.contains(&id), &mut budget).obstacles.iter().map(|f| f.id).collect()
}

/// Shape `at` as an obstacle when `glued` says a connector is glued to it: its facts, or `None` when it is none (for the shape alone: a group's
/// members are [`obstacles_of`]'s).
fn read_obstacle(reader: &Reader<'_>, at: &ShapeRef, glued: bool) -> Option<ObstacleFacts> {
    let layers = HiddenLayers::of(reader.doc(), at.owner);
    read_candidate(reader, at, &layers).ok().filter(|facts| facts.is_obstacle(glued))
}

#[test]
fn every_byte_is_read_by_mask_and_four_outranks_one_and_two() {
    for flags in 0..=255u8 {
        let kind = obj_kind(flags);
        assert_eq!(kind.placeable, flags & 1 != 0 && flags & 4 == 0, "{flags}: placeable");
        assert_eq!(kind.routable, flags & 2 != 0 && flags & 4 == 0, "{flags}: routable");
        assert_eq!(kind.neither, flags & 4 != 0, "{flags}: neither");
        assert_eq!(kind.members, flags & 8 != 0, "{flags}: members");
        assert_eq!(kind.undecided, flags & 7 == 0, "{flags}: undecided");
    }
    // The cases: 10 is a connector with the group flag noted, 6 is none.
    assert!(obj_kind(10).routable && obj_kind(10).members && !obj_kind(10).placeable);
    assert!(!obj_kind(6).routable && obj_kind(6).neither);
    // The flags no list names (16, 32, ...) do not disturb the four.
    assert_eq!(obj_kind(17), ObjKind { placeable: true, routable: false, neither: false, members: false, undecided: false });
    assert_eq!(obj_kind(16), ObjKind { placeable: false, routable: false, neither: false, members: false, undecided: true });
}

#[test]
fn a_number_is_flags_only_when_it_is_a_whole_number_of_a_byte() {
    for (value, want) in [
        (0.0, 0),
        (1.0, 1),
        (9.0, 9),
        (255.0, 255),
        (1.0000000001, 1),
        (0.9999999999, 1),
        (255.4, 255),
        (256.0, 0),
        (-1.0, 0),
        (f64::NAN, 0),
        (f64::INFINITY, 0),
        (f64::NEG_INFINITY, 0),
        (1.0e300, 0),
    ] {
        assert_eq!(flags_of(value), want, "{value}");
    }
}

#[test]
fn a_group_of_8_gives_its_members_and_a_group_of_9_is_one() {
    let members =
        |first: u32| vec![boxed(first, (1.0, 1.0, 1.0, 1.0), &[("ObjType", 1.0)]), boxed(first + 1, (3.0, 1.0, 1.0, 1.0), &[("ObjType", 1.0)])];
    let doc = doc_of(vec![
        group(10, (0.0, 0.0, 6.0, 3.0), 8.0, members(11)),
        group(20, (10.0, 0.0, 6.0, 3.0), 9.0, members(21)),
        group(30, (20.0, 0.0, 6.0, 3.0), 12.0, members(31)),
        group(40, (30.0, 0.0, 6.0, 3.0), 4.0, members(41)),
    ]);
    assert_eq!(found(&doc, 0, &[]), [11, 12], "8: the members, in order, and not the group");
    assert_eq!(found(&doc, 1, &[]), [20], "9: the group is one obstacle, its members are not looked at");
    assert_eq!(found(&doc, 2, &[]), [31, 32], "12 holds 8 and not 1: its members");
    assert_eq!(found(&doc, 3, &[]), Vec::<u32>::new(), "4 without 8: neither, and its members are no business of a route");
    // A member of a group is its box on the page: the group's place and the member's.
    let reader = Reader::new(&doc);
    let mut budget = 10;
    let facts = obstacles_of(&reader, &at(1), &HiddenLayers::default(), &|_| false, &mut budget).obstacles;
    assert_eq!(facts[0].bounds, Bounds { x0: 10.0, y0: 0.0, x1: 16.0, y1: 3.0 }, "a group is its own box");
    let mut budget = 10;
    let facts = obstacles_of(&reader, &at(0), &HiddenLayers::default(), &|_| false, &mut budget).obstacles;
    assert_eq!(facts[1].bounds, Bounds { x0: 3.0, y0: 1.0, x1: 4.0, y1: 2.0 }, "a member is its box through the group's frame");
}

#[test]
fn a_group_of_8_that_is_glued_is_still_no_obstacle_itself() {
    let doc = doc_of(vec![group(10, (0.0, 0.0, 6.0, 3.0), 8.0, vec![boxed(11, (1.0, 1.0, 1.0, 1.0), &[("ObjType", 1.0)])])]);
    assert_eq!(found(&doc, 0, &[10]), [11], "Glued or not");
    let facts = read_candidate(&Reader::new(&doc), &at(0), &HiddenLayers::default()).unwrap();
    assert_eq!(facts.check(true), Err(NotObstacle::GroupMembers));
}

#[test]
fn members_deeper_than_the_depth_are_not_looked_at() {
    // A chain of groups that hold 8, the last holding a placeable box: the box is `groups` levels below the top-level shape.
    let chain = |groups: usize| {
        let mut inner = vec![boxed(100, (1.0, 1.0, 1.0, 1.0), &[("ObjType", 1.0)])];
        for level in (0..groups).rev() {
            inner = vec![group(u32::try_from(level).unwrap() + 1, (0.0, 0.0, 10.0, 10.0), 8.0, inner)];
        }
        doc_of(inner)
    };
    // The top group is level 0 and its member level 1: a box at level 8 is taken, one at level 9 is not.
    assert_eq!(found(&chain(8), 0, &[]), [100], "eight groups: the box is at level 8");
    assert_eq!(found(&chain(9), 0, &[]), Vec::<u32>::new(), "nine groups: the box is past the depth");
    assert_eq!(MAX_MEMBER_DEPTH, 8);
}

#[test]
fn a_shape_that_reads_zero_is_an_obstacle_only_when_a_connector_is_glued_to_it() {
    let doc = doc_of(vec![
        boxed(1, (0.0, 0.0, 1.0, 1.0), &[]),
        boxed(2, (0.0, 0.0, 1.0, 1.0), &[("ObjType", 1.0)]),
        boxed(3, (0.0, 0.0, 1.0, 1.0), &[("ObjType", 4.0)]),
        boxed(4, (0.0, 0.0, 1.0, 1.0), &[("ObjType", 2.0)]),
        boxed(5, (0.0, 0.0, 1.0, 1.0), &[("ObjType", 5.0)]),
        boxed(6, (0.0, 0.0, 1.0, 1.0), &[("ObjType", 16.0)]),
        boxed(7, (0.0, 0.0, 1.0, 1.0), &[("ObjType", 3.0)]),
    ]);
    let reader = Reader::new(&doc);
    let check = |index: u32, glued: bool| {
        let facts = read_candidate(&reader, &at(index), &HiddenLayers::default()).unwrap();
        assert_eq!(read_obstacle(&reader, &at(index), glued).is_some(), facts.check(glued).is_ok());
        facts.check(glued)
    };
    assert_eq!((check(0, false), check(0, true)), (Err(NotObstacle::NotPlaced), Ok(())), "0: by the glue");
    assert_eq!((check(1, false), check(1, true)), (Ok(()), Ok(())), "1: always");
    assert_eq!((check(2, false), check(2, true)), (Err(NotObstacle::Neither), Err(NotObstacle::Neither)), "4: never");
    assert_eq!((check(3, false), check(3, true)), (Err(NotObstacle::Routable), Err(NotObstacle::Routable)), "2: routable, no node");
    assert_eq!(
        (check(4, true), check(5, false), check(5, true)),
        (Err(NotObstacle::Neither), Err(NotObstacle::NotPlaced), Ok(())),
        "5 is 4; 16 is none of the three"
    );
    assert_eq!((check(6, false), check(6, true)), (Ok(()), Ok(())), "3 holds 1 and 2: placeable");
    // The words are the answer of `shape.behavior`.
    assert_eq!(NotObstacle::NotPlaced.words(), "its placement behavior is Let the application decide and no connector is glued to it");
}

#[test]
fn the_pass_cells_are_read_one_for_each_direction() {
    let doc = doc_of(vec![
        boxed(1, (0.0, 0.0, 1.0, 1.0), &[("ObjType", 1.0), ("ShapePermeableX", 1.0)]),
        boxed(2, (0.0, 0.0, 1.0, 1.0), &[("ObjType", 1.0), ("ShapePermeableY", 1.0)]),
    ]);
    let reader = Reader::new(&doc);
    let x = read_obstacle(&reader, &at(0), false).unwrap();
    let y = read_obstacle(&reader, &at(1), false).unwrap();
    assert_eq!((x.pass_x, x.pass_y, y.pass_x, y.pass_y), (true, false, false, true), "Neither flag is read as both");
}

#[test]
fn a_guide_and_a_one_d_shape_are_no_obstacle() {
    let mut guide = boxed(1, (0.0, 0.0, 1.0, 1.0), &[("ObjType", 1.0)]);
    guide.kind = ShapeType::Guide;
    let line = boxed(2, (0.0, 0.0, 1.0, 1.0), &[("ObjType", 1.0), ("BeginX", 0.0), ("BeginY", 0.0), ("EndX", 1.0), ("EndY", 1.0)]);
    let doc = doc_of(vec![guide, line, boxed(3, (0.0, 0.0, 1.0, 1.0), &[("ObjType", 1.0)])]);
    let reader = Reader::new(&doc);
    let why = |index: u32| read_candidate(&reader, &at(index), &HiddenLayers::default()).err();
    assert_eq!([why(0), why(1), why(2)], [Some(NotObstacle::Guide), Some(NotObstacle::OneD), None]);
    // Glued or not, placeable or not: they never are.
    assert!(read_obstacle(&reader, &at(0), true).is_none() && read_obstacle(&reader, &at(1), true).is_none());
}

#[test]
fn a_deleted_shape_and_a_shape_with_no_box_are_no_obstacle() {
    let mut deleted = boxed(1, (0.0, 0.0, 1.0, 1.0), &[("ObjType", 1.0)]);
    deleted.del = true;
    let doc = doc_of(vec![
        deleted,
        boxed(2, (0.0, 0.0, 0.0, 1.0), &[("ObjType", 1.0)]),
        boxed(3, (0.0, 0.0, 1.0e300, 1.0), &[("ObjType", 1.0)]),
        boxed(4, (2.0e6, 0.0, 1.0, 1.0), &[("ObjType", 1.0)]),
        boxed(5, (0.0, 0.0, 1.0, 1.0), &[("ObjType", 1.0)]),
    ]);
    let reader = Reader::new(&doc);
    let why = |index: u32| read_candidate(&reader, &at(index), &HiddenLayers::default()).err();
    assert_eq!(
        [why(0), why(1), why(2), why(3), why(4)],
        [Some(NotObstacle::Deleted), Some(NotObstacle::NoBox), Some(NotObstacle::NoBox), Some(NotObstacle::NoBox), None]
    );
}

#[test]
fn a_turned_shape_is_the_box_that_holds_it() {
    let doc = doc_of(vec![boxed(1, (4.0, 4.0, 2.0, 1.0), &[("ObjType", 1.0), ("Angle", std::f64::consts::FRAC_PI_4)])]);
    let b = read_obstacle(&Reader::new(&doc), &at(0), false).unwrap().bounds;
    let half = 1.5 * std::f64::consts::FRAC_1_SQRT_2;
    for (got, want) in [(b.x0, 5.0 - half), (b.y0, 4.5 - half), (b.x1, 5.0 + half), (b.y1, 4.5 + half)] {
        assert!((got - want).abs() < 1.0e-9, "{b:?}");
    }
}

#[test]
fn a_hidden_layer_hides_an_obstacle() {
    let mut doc = doc_of(vec![
        boxed(1, (0.0, 0.0, 1.0, 1.0), &[("ObjType", 1.0)]),
        boxed(2, (0.0, 0.0, 1.0, 1.0), &[("ObjType", 1.0)]),
        boxed(3, (0.0, 0.0, 1.0, 1.0), &[("ObjType", 1.0)]),
        boxed(4, (0.0, 0.0, 1.0, 1.0), &[("ObjType", 1.0)]),
    ]);
    for name in ["Shown", "Hidden"] {
        add_layer(&mut doc, 1, &Settings { name: Some(name.to_owned()), ..Settings::default() }).unwrap();
    }
    set_layer(&mut doc, 1, 1, &Settings { visible: Some(false), ..Settings::default() }).unwrap();
    let mut members = |index: usize, list: &str| {
        let page = page_mut(&mut doc, 1).unwrap();
        let shape = Arc::make_mut(page.shapes.get_mut(index).unwrap());
        Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new("LayerMember"), Cell::constant(Value::from_text(list)));
    };
    members(0, "1"); // hidden alone
    members(1, "0;1"); // one of its layers is shown
    members(2, "7"); // names no layer
    let reader = Reader::new(&doc);
    let layers = HiddenLayers::of(&doc, Owner::Page(1));
    let hidden = |index: u32| read_candidate(&reader, &at(index), &layers).unwrap().hidden;
    assert_eq!([hidden(0), hidden(1), hidden(2), hidden(3)], [true, false, false, false], "Hidden when it lists layers and every one is");
    assert_eq!(read_candidate(&reader, &at(0), &layers).unwrap().check(false), Err(NotObstacle::Hidden));
    // And it is the rule `standing_of` states, for every list of the table.
    let table = layers::read_layers(&doc, 1).unwrap();
    let by_ix: HashMap<u32, &Layer> = table.iter().map(|l| (l.ix, l)).collect();
    for list in [vec![], vec![0], vec![1], vec![0, 1], vec![1, 9], vec![9]] {
        let mut shape = Shape::new(1);
        let text = list.iter().map(u32::to_string).collect::<Vec<_>>().join(";");
        let mut sheet = Sheet::default();
        sheet.cells.insert(CellName::new("LayerMember"), Cell::constant(Value::from_text(&text)));
        shape.sheet = Arc::new(sheet);
        assert_eq!(layers.hides(&reader, &SheetRef::Shape(at(0)), &shape), layers::standing_of(&list, &by_ix).hidden, "{list:?}");
    }
}

/// A list of layers that is a formula and no saved value hides a shape as its constant does, and the reader works each list out once.
#[test]
fn a_hidden_layer_a_formula_with_no_saved_value_names_hides_an_obstacle() {
    const SHAPES: u32 = 1_000;
    let mut doc = doc_of((1..=SHAPES).map(|id| boxed(id, (0.0, 0.0, 1.0, 1.0), &[("ObjType", 1.0)])).collect());
    for name in ["Shown", "Hidden"] {
        add_layer(&mut doc, 1, &Settings { name: Some(name.to_owned()), ..Settings::default() }).unwrap();
    }
    set_layer(&mut doc, 1, 1, &Settings { visible: Some(false), ..Settings::default() }).unwrap();
    // The shapes 1, 4, 7 ... are on the hidden layer, 2, 5, 8 ... on a formula that fails and 3, 6, 9 ... on the shown one.
    let formulas = ["0+1", "1/0", "1-1"];
    let page = page_mut(&mut doc, 1).unwrap();
    for index in 0..SHAPES as usize {
        let shape = Arc::make_mut(page.shapes.get_mut(index).unwrap());
        let cell = Cell::with_formula(formulas[index % 3], None);
        Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new("LayerMember"), cell);
    }
    let reader = Reader::new(&doc);
    let layers = HiddenLayers::of(&doc, Owner::Page(1));
    crate::draw::worked::reset_counts();
    let hidden: Vec<bool> = (0..SHAPES).map(|index| read_candidate(&reader, &at(index), &layers).unwrap().hidden).collect();
    let counted = crate::draw::worked::counts();
    assert_eq!(hidden.iter().filter(|h| **h).count(), 334, "the shapes whose formula names the hidden layer");
    assert_eq!(hidden[..3], [true, false, false]);
    assert_eq!(read_candidate(&reader, &at(0), &layers).unwrap().check(false), Err(NotObstacle::Hidden));
    assert_eq!((counted.worked_out, counted.evaluators, counted.unanswered), (u64::from(SHAPES), 1, 0), "{counted:?}");
}

/// With a work, each member is charged one step **before** it is read: the steps given are the members read, a step refused stops the walk, and the budget's cut and the work's refusal are
/// told apart.
#[test]
fn the_walk_of_the_members_charges_each_to_the_work_before_it_reads_it() {
    let members: Vec<Shape> = (0..50).map(|i| boxed(100 + i, (f64::from(i), 0.0, 1.0, 1.0), &[("ObjType", 1.0)])).collect();
    let doc = doc_of(vec![group(1, (0.0, 0.0, 60.0, 1.0), 8.0, members)]);
    let reader = Reader::new(&doc);
    let layers = HiddenLayers::default();
    let top = read_candidate(&reader, &at(0), &layers).unwrap();
    // Four steps for the members: four read, and the fifth refused before it is read.
    let (mut budget, mut work) = (100, Work::new(4));
    crate::tally::draw::reset();
    let found = candidates_below(&reader, &at(0), top, &layers, &mut budget, &mut work);
    assert_eq!(
        (found.obstacles.len(), found.refused, found.cut, budget, work.spent()),
        (4, true, false, 95, 4),
        "the group's look and four members' were taken from the budget"
    );
    assert!(crate::tally::draw::member_refs() <= 6, "no reference to a member past the one that was refused");
    // No step at all: no member read, and it is the work's refusal.
    let (mut budget, mut work) = (100, Work::new(0));
    let found = candidates_below(&reader, &at(0), top, &layers, &mut budget, &mut work);
    assert_eq!((found.obstacles.len(), found.refused, found.cut, budget), (0, true, false, 99));
    // A work that was spent already refuses the first member too.
    let (mut budget, mut work) = (100, Work::new(1));
    assert!(work.charge(1) && !work.charge(1));
    assert!(candidates_below(&reader, &at(0), top, &layers, &mut budget, &mut work).refused);
    // A budget that is spent first is a cut, and costs the steps of the members it let through.
    let (mut budget, mut work) = (11, Work::new(1_000));
    let found = candidates_below(&reader, &at(0), top, &layers, &mut budget, &mut work);
    assert_eq!((found.obstacles.len(), found.cut, found.refused, budget, work.spent()), (10, true, false, 0, 10));
    // Exactly the steps the members need: neither.
    let (mut budget, mut work) = (51, Work::new(50));
    let found = candidates_below(&reader, &at(0), top, &layers, &mut budget, &mut work);
    assert_eq!((found.obstacles.len(), found.cut, found.refused, work.spent()), (50, false, false, 50));
    // The same walk with no work to charge (`obstacles_of`) is never refused.
    let mut budget = 11;
    assert!(!obstacles_of(&reader, &at(0), &layers, &|_| true, &mut budget).refused);
}

#[test]
fn the_walk_of_the_members_is_charged_and_stops_with_its_budget() {
    let members: Vec<Shape> = (0..50).map(|i| boxed(100 + i, (f64::from(i), 0.0, 1.0, 1.0), &[("ObjType", 1.0)])).collect();
    let doc = doc_of(vec![group(1, (0.0, 0.0, 60.0, 1.0), 8.0, members)]);
    let reader = Reader::new(&doc);
    let mut budget = 11;
    let read = obstacles_of(&reader, &at(0), &HiddenLayers::default(), &|_| false, &mut budget);
    assert_eq!((read.obstacles.len(), read.cut, budget), (10, true, 0), "the group and ten members were looked at, and the rest was not");
    let mut budget = 51;
    let read = obstacles_of(&reader, &at(0), &HiddenLayers::default(), &|_| false, &mut budget);
    assert_eq!((read.obstacles.len(), read.cut, budget), (50, false, 0), "exactly enough");
    let mut budget = 0;
    assert!(obstacles_of(&reader, &at(0), &HiddenLayers::default(), &|_| false, &mut budget).cut);
}

/// A group of 200,000 members read with a budget of 50 looks at 50 shapes and makes no more references to members than that (the groups open at a time, each with the next
/// member to look at, are at most [`MAX_MEMBER_DEPTH`], whatever a group holds).
#[test]
fn a_group_of_200000_members_is_read_to_its_budget_and_no_references_are_made_past_it() {
    let members: Vec<Shape> = (0..200_000).map(|i| boxed(i + 10, (0.0, 0.0, 1.0, 1.0), &[("ObjType", 1.0)])).collect();
    let doc = doc_of(vec![group(1, (0.0, 0.0, 1.0, 1.0), 8.0, members)]);
    let reader = Reader::new(&doc);
    let mut budget = 50;
    crate::tally::draw::reset();
    let read = obstacles_of(&reader, &at(0), &HiddenLayers::default(), &|_| false, &mut budget);
    assert_eq!((read.obstacles.len(), read.cut), (49, true));
    let made = crate::tally::draw::member_refs();
    assert!(made <= 60, "{made} references to members were made for a read of 50 shapes");
}

#[test]
fn the_shapes_a_connector_end_is_glued_to_are_found_in_one_pass_and_a_row_of_another_cell_is_none() {
    let mut doc = doc_of(vec![]);
    let row = |from: u32, cell: &str, to: u32| Connect { from_sheet: from, from_cell: Some(Arc::from(cell)), to_sheet: to, ..Connect::default() };
    page_mut(&mut doc, 1).unwrap().connects = Connects::from_vec(vec![
        row(10, "BeginX", 1),
        row(10, "EndX", 2),
        row(11, "EndY", 2),
        row(12, "PinX", 3),
        row(13, "BeginX", 13),
        Connect { from_sheet: 14, to_sheet: 4, ..Connect::default() },
    ]);
    assert_eq!(glued_to(&doc, 1), HashSet::from([1, 2]));
    assert!(glued_to(&doc, 9).is_empty(), "a page that is not there");
}

#[test]
fn gluing_makes_a_shape_that_reads_none_of_1_2_and_4_placeable_and_leaves_the_others() {
    let mut doc = doc_of(vec![
        boxed(1, (0.0, 0.0, 1.0, 1.0), &[]),
        boxed(2, (0.0, 0.0, 1.0, 1.0), &[("ObjType", 8.0)]),
        boxed(3, (0.0, 0.0, 1.0, 1.0), &[("ObjType", 1.0)]),
        boxed(4, (0.0, 0.0, 1.0, 1.0), &[("ObjType", 4.0)]),
        boxed(5, (0.0, 0.0, 1.0, 1.0), &[("ObjType", 2.0)]),
        boxed(6, (0.0, 0.0, 1.0, 1.0), &[("ObjType", 16.0)]),
        boxed(7, (0.0, 0.0, 1.0, 1.0), &[("BeginX", 0.0), ("BeginY", 0.0), ("EndX", 1.0), ("EndY", 1.0)]),
    ]);
    let mut guide = boxed(8, (0.0, 0.0, 1.0, 1.0), &[]);
    guide.kind = ShapeType::Guide;
    page_mut(&mut doc, 1).unwrap().shapes.push(Arc::new(guide));
    let written: Vec<bool> = (1..=9).map(|id| make_placeable(&mut doc, 1, id).unwrap()).collect();
    assert_eq!(
        written,
        [true, true, false, false, false, true, false, false, false],
        "a shape that holds 1, 2 or 4, a line, a guide and a shape that is not there are left"
    );
    let own = |id: u32| {
        let shape = doc.shape(&doc.find_shape(Owner::Page(1), id).unwrap()).unwrap();
        shape.sheet.cell("ObjType").and_then(|c| c.value.as_ref()?.number())
    };
    assert_eq!([own(1), own(2), own(3), own(4), own(5), own(6), own(7)], [Some(1.0), Some(9.0), Some(1.0), Some(4.0), Some(2.0), Some(17.0), None]);
    assert!(!make_placeable(&mut doc, 1, 1).unwrap(), "once is enough: the shape reads 1 now");
}

/// The shapes a Re-Layout glues are found already (one walk of the page by the caller): making them placeable is one read of the document and one batch of writes, whatever their
/// number, and no search for a shape by its `ID` (10,000 searches of a page of 10,000 shapes are 50 million visits).
#[test]
fn many_shapes_are_made_placeable_in_one_batch_with_no_search() {
    let mut doc = Document::new_blank();
    page_mut(&mut doc, 1).unwrap().shapes = ShapeList::from_vec((1..=10_000).map(|id| Arc::new(Shape::new(id))).collect());
    let targets: Vec<ShapeRef> = (0..10_000).map(at).collect();
    diacraft_doc::work::reset();
    assert_eq!(make_all_placeable(&mut doc, &targets).unwrap(), 10_000);
    assert_eq!(diacraft_doc::work::finds_visited(), 0, "no search for a shape");
    assert!(
        diacraft_doc::work::resolver_builds() < 100,
        "the lookups are built once for the batch, not for each shape: {}",
        diacraft_doc::work::resolver_builds()
    );
    // Written once: every shape reads 1 now, and a second call has nothing to write.
    assert_eq!(make_all_placeable(&mut doc, &targets).unwrap(), 0);
    let reader = Reader::new(&doc);
    assert!(targets.iter().all(|at| flags_of(reader.number(&SheetRef::Shape(at.clone()), "ObjType")) == 1));
}

#[test]
fn a_guarded_object_type_is_left_as_it_is_and_the_call_is_no_error() {
    let mut doc = doc_of(vec![boxed(1, (0.0, 0.0, 1.0, 1.0), &[])]);
    let guarded = Cell::with_formula("GUARD(0)", Value::from_number(0.0));
    let page = page_mut(&mut doc, 1).unwrap();
    Arc::make_mut(&mut Arc::make_mut(page.shapes.get_mut(0).unwrap()).sheet).cells.insert(CellName::new("ObjType"), guarded);
    let before = doc.clone();
    assert!(!make_placeable(&mut doc, 1, 1).unwrap());
    assert_eq!(doc, before);
}
