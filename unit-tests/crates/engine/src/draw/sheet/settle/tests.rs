use diacraft_doc::Document;

use super::*;

/// What is granted never passes what is asked or what is left, and what is taken off is what is granted.
#[test]
fn the_shapes_granted_are_the_least_of_what_is_asked_and_what_is_left() {
    for (left, want) in [(0, 0), (0, 5), (5, 0), (5, 3), (3, 5), (256, 256), (usize::MAX, usize::MAX), (usize::MAX, 1), (1, usize::MAX)] {
        let (granted, rest) = grant(left, want);
        assert!(granted <= left && granted <= want, "{left} {want}: {granted}");
        assert_eq!(granted.saturating_add(rest), left, "{left} {want}: what is granted is taken off");
        assert_eq!(granted, left.min(want));
    }
}

/// The shapes whose fields the pages an edit reached may refresh are shared by every commit one inside another: what one takes the next does not have.
#[test]
fn the_allowance_for_fields_is_one_for_every_commit_inside_an_edit() {
    FIELD_SHAPES.with(|left| left.set(10));
    assert_eq!(take_field_shapes(4), 4);
    assert_eq!(take_field_shapes(4), 4);
    assert_eq!(take_field_shapes(4), 2, "only what is left");
    assert_eq!(take_field_shapes(4), 0);
    FIELD_SHAPES.with(|left| left.set(0));
}

/// Page 1 ("One") holds shape 3, whose width the fields read; each of the `pages` pages after it holds a shape 10 with a field whose row reads that width through `Pages[One]!`.
pub(super) fn pages_with_fields(pages: u32) -> Document {
    use diacraft_doc::{RowKey, TextPart};
    use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};
    let mut b = DocBuilder::new().page(1, PageBuilder::new().name("One").shape(ShapeBuilder::new(3).cell("Width", "5")));
    for p in 2..=pages + 1 {
        let shape = ShapeBuilder::new(10).text_parts(vec![TextPart::Fld { ix: 0, text: std::sync::Arc::from("5") }]).row_formula(
            "Field",
            None,
            RowKey::Ix(0),
            "Value",
            "Pages[One]!Sheet.3!Width",
            "5",
        );
        b = b.page(p, PageBuilder::new().shape(shape));
    }
    b.build()
}

/// The width of shape 3 written as 7, and what that changed on page 1.
pub(super) fn written_width(doc: &mut Document) -> Changes {
    use diacraft_doc::{CellEdit, Value, WriteOrigin};
    let at = ShapeRef::top(Owner::Page(1), 0);
    doc.write_cell(&SheetRef::Shape(at.clone()), &CellAddr::direct("Width"), CellEdit::Value(Value::from_text("7")), WriteOrigin::Drawing).unwrap();
    Changes { cells: vec![(SheetRef::Shape(at), CellAddr::direct("Width"))], ..Changes::default() }
}

/// The text of the field of shape 10 of page `page`.
pub(super) fn field_text(doc: &Document, page: u32) -> String {
    let shape = doc.shape(&ShapeRef::top(Owner::Page(page), 0)).unwrap();
    shape
        .text
        .as_ref()
        .map(|t| {
            t.parts
                .iter()
                .map(|p| match p {
                    diacraft_doc::TextPart::Fld { text, .. } => text.to_string(),
                    _ => String::new(),
                })
                .collect()
        })
        .unwrap_or_default()
}

/// **The commits that work the text of a reached page's fields out are charged to the budget the routing shares** (the security scan's finding): the steps `commit_within` reports are every
/// step the commits took, the commit of the write and the one for the text of each field, and not the first commit's alone.
#[test]
fn the_commits_of_the_fields_of_reached_pages_are_charged_to_the_budget_of_the_commit() {
    let mut doc = pages_with_fields(40);
    let changes = written_width(&mut doc);
    diacraft_calc::work::reset();
    let mut left = Budget::DEFAULT_STEPS;
    commit_within(&mut doc, 1, &changes, &mut left).unwrap();
    let (charged, committed) = (Budget::DEFAULT_STEPS - left, diacraft_calc::work::steps());
    assert_eq!(diacraft_calc::work::commits(), 41, "the commit of the write and one for the text of each field");
    assert_eq!(field_text(&doc, 41), "7", "the fields of the reached pages are refreshed");
    assert!(charged >= committed, "what the call is charged ({charged}) is at least what its commits took ({committed})");
}

/// A budget the commit of the write fits and the fields of forty pages pass: **the call is refused in words, within the budget**, as a routing that passes it is.
#[test]
fn a_budget_the_fields_of_reached_pages_pass_is_refused_in_words_and_not_passed() {
    let mut measured = pages_with_fields(40);
    let changes = written_width(&mut measured);
    diacraft_calc::work::reset();
    let mut left = Budget::DEFAULT_STEPS;
    commit_within(&mut measured, 1, &changes, &mut left).unwrap();
    // The steps of all the commits, the first and the forty after it: half of them is more than the first takes and less than all.
    let budget = diacraft_calc::work::steps() / 2;
    let mut doc = pages_with_fields(40);
    written_width(&mut doc);
    diacraft_calc::work::reset();
    let mut left = budget;
    let refused = commit_within(&mut doc, 1, &changes, &mut left).unwrap_err();
    assert!(refused.past_steps && refused.message.contains("too large to recalculate"), "{refused:?}");
    let (charged, committed) = (budget - left, diacraft_calc::work::steps());
    assert!(committed <= budget, "the commits took {committed} steps of {budget}");
    assert!(charged >= committed, "a refused call is charged ({charged}) what its commits took ({committed})");
}

/// The outermost call of a thread outside an edit gives the allowance, and a call inside it does not give it again.
#[test]
fn a_call_inside_a_call_does_not_give_the_allowance_for_fields_again() {
    FIELD_SHAPES.with(|left| left.set(0));
    let outer = CallScope::enter();
    assert_eq!(FIELD_SHAPES.with(std::cell::Cell::get), crate::draw::fields::MAX_AUTO_SHAPES, "the call is given its allowance");
    assert_eq!(take_field_shapes(10), 10);
    {
        let _inner = CallScope::enter();
        let _routing = ReachDepth::enter();
        assert_eq!(FIELD_SHAPES.with(std::cell::Cell::get), crate::draw::fields::MAX_AUTO_SHAPES - 10, "what the call took is not given back");
    }
    drop(outer);
    let _next = CallScope::enter();
    assert_eq!(FIELD_SHAPES.with(std::cell::Cell::get), crate::draw::fields::MAX_AUTO_SHAPES, "the next call is given its own");
}

/// A routing of reached pages inside another, to [`MAX_REACH_DEPTH`] deep, and no deeper: the next is refused, and one that ends makes room for the next.
#[test]
fn the_routings_of_reached_pages_one_inside_another_are_bounded() {
    let mut held: Vec<ReachDepth> = Vec::new();
    for _ in 0..MAX_REACH_DEPTH {
        held.push(ReachDepth::enter().expect("room"));
    }
    assert!(ReachDepth::enter().is_none(), "one more than the most is refused");
    held.pop();
    let again = ReachDepth::enter();
    assert!(again.is_some(), "a routing that ended leaves room");
    drop(again);
    held.clear();
    assert_eq!(REACH_DEPTH.with(std::cell::Cell::get), 0, "every routing that ended has given its place back");
}

/// A page of box 10, box 11 and a connector 12 whose begin is glued to box 10 (the shapes are at places 0, 1 and 2 of the page).
fn glued() -> Document {
    use diacraft_doc::{Connect, Connects};
    use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};
    let boxed =
        |id: u32| ShapeBuilder::new(id).cell("PinX", "1").cell("PinY", "1").cell("Width", "2").cell("Height", "1").cell("FillForegnd", "#ff0000");
    let wire = ShapeBuilder::new(12).cell("BeginX", "1").cell("BeginY", "1").cell("EndX", "5").cell("EndY", "1").cell("Width", "4");
    let mut doc = DocBuilder::new().page(1, PageBuilder::new().shape(boxed(10)).shape(boxed(11)).shape(wire)).build();
    let page = doc.pages.get_mut(0).map(std::sync::Arc::make_mut).unwrap();
    page.connects = Connects::from_vec(vec![Connect {
        from_sheet: 12,
        from_cell: Some(std::sync::Arc::from("BeginX")),
        to_sheet: 10,
        to_cell: Some(std::sync::Arc::from("Connections.X1")),
        ..Connect::default()
    }]);
    doc
}

/// Writes cell `name` of the shape at place `place` of page 1.
fn write(doc: &mut Document, place: u32, name: &str, value: &str) {
    use diacraft_doc::{CellEdit, WriteOrigin};
    let sheet = SheetRef::Shape(ShapeRef::top(Owner::Page(1), place));
    doc.write_cell(&sheet, &CellAddr::direct(name), CellEdit::Value(Value::from_text(value)), WriteOrigin::Drawing).unwrap();
}

/// The shapes a recalculation moved are the shapes that are not connectors and hold another value in a cell of their pose, size or outline: a box that was
/// resized is one, a box that was only recoloured is not, and a connector whose end followed a box is not (it is a follower of the box, and not a shape the edit is about).
#[test]
fn the_shapes_a_recalculation_moved_are_the_boxes_whose_pose_or_size_cells_hold_another_value() {
    let was = glued();
    let mut now = was.clone();
    write(&mut now, 0, "Width", "3");
    write(&mut now, 1, "FillForegnd", "#00ff00");
    write(&mut now, 2, "EndX", "7");
    assert_eq!(recalculated_shapes(&was, &now, 1), vec![10]);
    // The pin of the other box: it moved too.
    write(&mut now, 1, "PinY", "4");
    assert_eq!(recalculated_shapes(&was, &now, 1), vec![10, 11]);
}

/// A cell that was worked out to the number it held, or to it in other digits, is no move, and nor is a link to a style: a theme links every shape of a page and changes no size, and a
/// connector routed again for it would lose the place a person gave its label.
#[test]
fn a_value_worked_out_to_the_number_it_had_and_a_link_to_a_style_are_no_move() {
    let was = glued();
    let mut now = was.clone();
    write(&mut now, 0, "Width", "2.0000000000001");
    write(&mut now, 1, "Height", "1");
    let linked = crate::draw::shape_mut(&mut now, 1, &[1]).unwrap();
    std::sync::Arc::make_mut(&mut linked.sheet).links.text = Some(5);
    let linked = crate::draw::shape_mut(&mut now, 1, &[0]).unwrap();
    std::sync::Arc::make_mut(&mut linked.sheet).links.line = Some(5);
    assert_eq!(recalculated_shapes(&was, &now, 1), Vec::<u32>::new());
    // A width that differs by more than a billionth is a move.
    write(&mut now, 0, "Width", "2.000001");
    assert_eq!(recalculated_shapes(&was, &now, 1), vec![10]);
}

/// A page that holds no glue has no connector to follow anything, and the two drawings are not compared; a page that is not there gives none.
#[test]
fn a_page_with_no_glue_and_a_page_that_is_not_there_list_no_shape() {
    let was = glued();
    let mut now = was.clone();
    write(&mut now, 0, "Width", "3");
    assert_eq!(recalculated_shapes(&was, &now, 1), vec![10]);
    let page = now.pages.get_mut(0).map(std::sync::Arc::make_mut).unwrap();
    page.connects = diacraft_doc::Connects::new();
    assert_eq!(recalculated_shapes(&was, &now, 1), Vec::<u32>::new(), "no glue");
    assert_eq!(recalculated_shapes(&was, &now, 9), Vec::<u32>::new(), "no page 9");
}

/// A session with boxes A at (3, 4) and B at (9, 4) and a placeable box W between them, A and B joined by connector K glued to the whole of each: K goes round W.
fn walled() -> (crate::Session, u32, u32) {
    let mut s = crate::Session::new();
    s.execute("file.new", &serde_json::json!({})).unwrap();
    let drop = |s: &mut crate::Session, x: f64| {
        let made = s.execute("shape.drop", &serde_json::json!({"master": "rectangle", "page": 1, "x": x, "y": 4.0})).unwrap();
        u32::try_from(made["id"].as_u64().unwrap()).unwrap()
    };
    let (a, b, w) = (drop(&mut s, 3.0), drop(&mut s, 9.0), drop(&mut s, 6.0));
    s.execute("shape.set_behavior", &serde_json::json!({"ids": [w], "placement": "route_around"})).unwrap();
    let k = s.execute("connector.add", &serde_json::json!({"from": {"id": a}, "to": {"id": b}})).unwrap();
    (s, a, u32::try_from(k["id"].as_u64().unwrap()).unwrap())
}

/// A connector routed when the edit's routing work has run out takes the first route, and is said.
#[test]
fn a_connector_routed_past_the_edits_routing_work_takes_the_first_route_and_is_said() {
    let (s, _, k) = walled();
    let mut doc = s.document().unwrap().clone();
    let before = doc.clone();
    let _call = CallScope::enter();
    OBSTACLE_STEPS.with(|left| left.set(10));
    let mut steps = Budget::DEFAULT_STEPS;
    let routing = Routing { steps: &mut steps, limit: 10, strict: false, anchors: None, follow: &[] };
    let done = route_after_within(&mut doc, &before, 1, &[], &[], &[k], routing).unwrap();
    assert_eq!(done.not_around, vec![k]);
    OBSTACLE_STEPS.with(|left| left.set(MAX_WORK_PER_EDIT));
    let mut steps = Budget::DEFAULT_STEPS;
    let routing = Routing { steps: &mut steps, limit: 10, strict: false, anchors: None, follow: &[] };
    assert!(route_after_within(&mut doc, &before, 1, &[], &[], &[k], routing).unwrap().not_around.is_empty());
}

/// The routing work of each move of a drag on a page of `n` other boxes and `n` other connectors, and the steps of the evaluator, after the first move: what the edit took off
/// [`MAX_WORK_PER_EDIT`].
fn drag(n: u32) -> Vec<u64> {
    use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};
    let (mut s, a, _) = walled();
    let mut page = PageBuilder::new();
    for i in 0..n {
        let (x, y) = (f64::from(i % 50) * 0.5, 20.0 + f64::from(i / 50));
        page = page.shape(
            ShapeBuilder::new(10_000 + i)
                .cell("PinX", &x.to_string())
                .cell("PinY", &y.to_string())
                .cell("Width", "0.25")
                .cell("Height", "0.25")
                .cell("ObjType", "1"),
        );
        let line = ShapeBuilder::new(20_000 + i)
            .cell("BeginX", &x.to_string())
            .cell("BeginY", &(y + 0.4).to_string())
            .cell("EndX", &(x + 0.3).to_string())
            .cell("EndY", &(y + 0.4).to_string())
            .set(crate::draw::read::route_marker(), diacraft_doc::Cell::constant(Value::from_text("1")));
        page = page.shape(line);
    }
    let more = DocBuilder::new().page(1, page).build();
    s.edit("a crowded page", |doc| {
        let held = crate::draw::page_mut(doc, 1).unwrap();
        for shape in more.pages.iter().next().unwrap().shapes.iter() {
            held.shapes.push(std::sync::Arc::clone(shape));
        }
        Ok(())
    })
    .unwrap();
    (0..4)
        .map(|_| {
            s.execute("shape.move", &serde_json::json!({"ids": [a], "dx": 0.0, "dy": 0.25})).unwrap();
            MAX_WORK_PER_EDIT - OBSTACLE_STEPS.with(std::cell::Cell::get)
        })
        .collect()
}

/// On a page of thousands of shapes and connectors, which the edit that made it read whole (its landings are looked for), each move of a drag costs the walk
/// of the page's shapes and the reads of what it changed: it grows with the page by the walk alone, and no move reads the page whole again.
#[test]
fn a_drag_on_a_large_page_walks_it_each_move_and_reads_only_what_changed() {
    let (small, large) = (drag(1_000), drag(2_000));
    eprintln!("routing work of four moves: {small:?} on 2,000 more shapes, {large:?} on 4,000");
    for (later, more) in small.iter().zip(&large) {
        assert!(more - later <= 2 * 2_000 + 500, "the walk of the 2,000 more shapes and little else: {small:?} {large:?}");
        assert!(*later <= small[0] + 500 && *more <= large[0] + 500, "no move reads the page whole: {small:?} {large:?}");
    }
}

/// A layout that panics puts the lanes the thread held back, so the next layout on the thread does not see them.
#[test]
fn lanes_are_put_back_when_a_layout_panics() {
    assert!(lanes_of(1).is_none());
    let panicked = std::panic::catch_unwind(|| with_lanes(1, Lanes::default(), || panic!("layout panicked")));
    assert!(panicked.is_err(), "the layout panicked");
    assert!(lanes_of(1).is_none(), "the lanes of a layout that panicked are put back");
}
