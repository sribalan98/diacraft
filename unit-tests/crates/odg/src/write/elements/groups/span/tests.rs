use super::super::*;
use crate::write::elements::groups::tests::*;
use diacraft_doc::CellName;
use std::sync::Arc;

/// The span of both: nothing is the other, a member that is not numbers makes the whole so, and two boxes are the box of both (each edge the nearer of the two).
#[test]
fn two_spans_join_into_the_box_of_both_and_a_member_that_is_not_numbers_spoils_the_whole() {
    let a = Span::Box((1.0, 2.0, 5.0, 6.0));
    let b = Span::Box((0.0, 3.0, 4.0, 9.0));
    assert_eq!(a.join(b), Span::Box((0.0, 2.0, 5.0, 9.0)));
    assert_eq!(b.join(a), Span::Box((0.0, 2.0, 5.0, 9.0)));
    assert_eq!(Span::Empty.join(a), a);
    assert_eq!(a.join(Span::Empty), a);
    assert_eq!(Span::Empty.join(Span::Empty), Span::Empty);
    assert_eq!(Span::Unreadable.join(a), Span::Unreadable);
    assert_eq!(a.join(Span::Unreadable), Span::Unreadable);
    assert_eq!(Span::Unreadable.join(Span::Empty), Span::Unreadable);
    assert_eq!(Span::Empty.join(Span::Unreadable), Span::Unreadable);
}

/// A span carried into a parent's frame: nothing stays nothing, a member that is not numbers stays so and so does a box with no map, and a box by a map is the box of
/// its four corners (a shift moves it, a quarter turn about the origin swaps its sides).
#[test]
fn a_span_carried_into_the_parents_frame_is_the_box_of_its_corners_by_the_map() {
    let b = Span::Box((1.0, 2.0, 5.0, 6.0));
    let shift = Affine { e: 10.0, f: 20.0, ..Affine::IDENTITY };
    assert_eq!(Span::Empty.carried(Some(shift)), Span::Empty);
    assert_eq!(Span::Empty.carried(None), Span::Empty);
    assert_eq!(Span::Unreadable.carried(Some(shift)), Span::Unreadable);
    assert_eq!(Span::Unreadable.carried(None), Span::Unreadable);
    assert_eq!(b.carried(None), Span::Unreadable, "a map that is not numbers");
    assert_eq!(b.carried(Some(shift)), Span::Box((11.0, 22.0, 15.0, 26.0)));
    assert_eq!(b.carried(Some(Affine::IDENTITY)), b);
    let quarter = Affine { a: 0.0, b: 1.0, c: -1.0, d: 0.0, e: 0.0, f: 0.0 };
    assert_eq!(b.carried(Some(quarter)), Span::Box((-6.0, 1.0, -2.0, 5.0)), "x' = -y and y' = x");
}

fn a_group(local_pin: f64) -> NewShape {
    let mut shape = Shape::new(7);
    shape.kind = diacraft_doc::ShapeType::Group;
    let sheet = Arc::make_mut(&mut shape.sheet);
    for (name, v) in [("PinX", 1.0), ("PinY", 1.0), ("Width", 2.0), ("Height", 2.0), ("LocPinX", local_pin), ("LocPinY", local_pin)] {
        sheet.cells.insert(CellName::new(name), number(v));
    }
    NewShape {
        shape: Arc::new(shape),
        after: crate::write::changes::compare::Anchor::First,
        parent: None,
        in_group: None,
        outer: Affine::IDENTITY,
        outer_turn: crate::write::elements::own::PageTurn::NONE,
        at: diacraft_doc::ShapeRef::top(diacraft_doc::Owner::Page(0), 0),
    }
}

/// What `check_frame` says of a group by what its members take up: the words when there is nothing, or a member is not numbers (the pass that finds the span never
/// gives a group with members an empty one, so those are the words of a bug that is said and not a crash), `Ok(true)` for the box with the pin at its middle, and `Ok(false)` for
/// a frame that is not the box and for a pin elsewhere.
#[test]
fn check_frame_says_words_for_no_span_and_a_member_that_is_not_numbers_and_tells_the_box_from_what_is_not() {
    let refused = |g: &NewShape, span: Span| match check_frame(g, span) {
        Err(WriteError::Unsupported(words)) => words,
        other => panic!("not refused: {other:?}"),
    };
    let g = a_group(1.0);
    assert_eq!(refused(&g, Span::Empty), "a new group with no members");
    assert_eq!(refused(&g, Span::Unreadable), "a new group with a member whose frame is not numbers");
    assert!(matches!(check_frame(&g, Span::Box((0.0, 0.0, 2.0, 2.0))), Ok(true)), "the box, the pin at the middle");
    assert!(matches!(check_frame(&g, Span::Box((0.0, 0.0, 2.0, 2.5))), Ok(false)), "a frame that is not the box");
    assert!(matches!(check_frame(&a_group(0.5), Span::Box((0.0, 0.0, 2.0, 2.0))), Ok(false)), "a pin that is not at the middle");
}

/// A shape with the frame cells `LocPin` at the middle, at (`x`, `y`), `w` by `h`, turned `angle` radians.
fn framed(id: u32, (x, y): (f64, f64), (w, h): (f64, f64), angle: f64) -> diacraft_doc::Shape {
    let mut shape = diacraft_doc::Shape::new(id);
    let sheet = Arc::make_mut(&mut shape.sheet);
    for (name, value) in [("PinX", x), ("PinY", y), ("Width", w), ("Height", h), ("LocPinX", w / 2.0), ("LocPinY", h / 2.0), ("Angle", angle)] {
        sheet.cells.insert(CellName::new(name), number(value));
    }
    shape
}

/// **What a group takes up is the box of its members' box, as the reader counts it**: a turned group inside a group takes up its members' upright box carried by its turn, and not the
/// box of its members' own corners, which is smaller where they do not fill that box.
#[test]
fn a_turned_group_inside_a_group_takes_up_the_box_of_its_members_box_carried_by_its_turn() {
    // Two unit squares at the opposite corners of a 5 by 5 box, the group turned an eighth of a turn about its middle at (10, 10).
    let mut group = framed(3, (10.0, 10.0), (5.0, 5.0), std::f64::consts::FRAC_PI_4);
    group.kind = diacraft_doc::ShapeType::Group;
    group.children = [framed(1, (0.5, 0.5), (1.0, 1.0), 0.0), framed(2, (4.5, 4.5), (1.0, 1.0), 0.0)].into_iter().map(Arc::new).collect();
    let mut steps = 0;
    let half = 2.5 * std::f64::consts::SQRT_2;
    match span_of(&group, &mut steps) {
        Span::Box((x0, y0, x1, y1)) => {
            for (got, want) in [(x0, 10.0 - half), (y0, 10.0 - half), (x1, 10.0 + half), (y1, 10.0 + half)] {
                assert!((got - want).abs() < 1e-9, "{got} against {want}");
            }
        }
        other => panic!("{other:?}"),
    }
    assert_eq!(steps, 3, "one step for each shape");
    // The same group in a group of its own: the box carried once more, by the outer group's map (upright, at the origin).
    let mut outer = framed(4, (0.0, 0.0), (20.0, 20.0), 0.0);
    outer.kind = diacraft_doc::ShapeType::Group;
    outer.children = std::iter::once(Arc::new(group)).collect();
    let mut steps = 0;
    assert!(matches!(span_of(&outer, &mut steps), Span::Box((x0, _, _, _)) if (x0 - (10.0 - half - 10.0)).abs() < 1e-9));
}
