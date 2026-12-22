use kurbo::{BezPath, Circle, Shape as _};

use super::*;
use crate::draw::slant_glue::shared_pair;

/// A box `w` by `h` whose middle is at (`x`, `y`).
fn boxed(x: f64, y: f64, w: f64, h: f64) -> Box2 {
    ((x - w / 2.0, y - h / 2.0), (x + w / 2.0, y + h / 2.0))
}

/// A closed path through `points`.
fn polygon(points: &[P]) -> BezPath {
    let mut path = BezPath::new();
    for (i, p) in points.iter().enumerate() {
        if i == 0 { path.move_to(*p) } else { path.line_to(*p) }
    }
    path.close_path();
    path
}

pub(super) fn rectangle(((x0, y0), (x1, y1)): Box2) -> Vec<BezPath> {
    vec![polygon(&[(x0, y0), (x1, y0), (x1, y1), (x0, y1)])]
}

/// The diamond whose corners are the middles of the sides of box `b`.
fn diamond(((x0, y0), (x1, y1)): Box2) -> Vec<BezPath> {
    let (cx, cy) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
    vec![polygon(&[(cx, y0), (x1, cy), (cx, y1), (x0, cy)])]
}

/// The triangle of box `b` with its point at the middle of the top side.
pub(super) fn triangle(((x0, y0), (x1, y1)): Box2) -> Vec<BezPath> {
    vec![polygon(&[(x0, y0), (x1, y0), ((x0 + x1) / 2.0, y1)])]
}

/// The circle that fills the square box `b`.
pub(super) fn circle(((x0, y0), (x1, y1)): Box2) -> Vec<BezPath> {
    vec![Circle::new(((x0 + x1) / 2.0, (y0 + y1) / 2.0), (x1 - x0) / 2.0).to_path(1.0e-10)]
}

pub(super) fn near(got: P, want: P) -> bool {
    (got.0 - want.0).abs() <= 1.0e-6 && (got.1 - want.1).abs() <= 1.0e-6
}

fn ends(a: Box2, b: Box2, edges: [Edge<'_>; 2]) -> Option<(P, P)> {
    on_outlines(a, b, edges, &mut Work::default())
}

#[test]
fn outlines_that_fill_their_boxes_give_the_ends_on_the_boxes_to_the_last_digit() {
    for (a, b) in [
        (boxed(3.0, 6.0, 2.0, 1.0), boxed(6.0, 6.5, 2.0, 1.0)),
        (boxed(6.0, 6.5, 2.0, 1.0), boxed(3.0, 6.0, 2.0, 1.0)),
        (boxed(4.25, 7.25, 2.0, 1.0), boxed(4.75, 5.25, 2.0, 1.0)),
        (boxed(4.75, 5.25, 2.0, 1.0), boxed(4.25, 7.25, 2.0, 1.0)),
        (boxed(0.0, 0.0, 4.0, 4.0), boxed(5.0, 1.0, 2.0, 1.0)),
        (boxed(0.1, 0.3, 0.7, 0.9), boxed(5.3, 0.7, 1.1, 0.3)),
    ] {
        let want = shared_pair(a, b);
        assert!(want.is_some(), "{a:?} {b:?}");
        let (pa, pb) = (rectangle(a), rectangle(b));
        assert_eq!(ends(a, b, [Edge::Paths(&pa), Edge::Paths(&pb)]), want, "rectangles {a:?} {b:?}");
        assert_eq!(ends(a, b, [Edge::Box, Edge::Box]), want, "boxes {a:?} {b:?}");
        assert_eq!(ends(a, b, [Edge::Box, Edge::Paths(&pb)]), want, "a box and a rectangle {a:?} {b:?}");
    }
}

#[test]
fn a_leg_ends_on_a_diamond_beside_a_box_at_each_height_from_either_end_and_either_side() {
    let a = boxed(3.0, 6.0, 2.0, 1.0);
    for step in 0..=4 {
        let rise = f64::from(step) / 10.0;
        // The diamond to the right, a little higher: the leg at the middle of y 5.5 + rise to 6.5, onto the diamond's lower left side, `rise` inside its box.
        let b = boxed(6.0, 6.0 + rise, 2.0, 1.0);
        let (y, on) = (6.0 + rise / 2.0, diamond(b));
        let (begin, end) = ends(a, b, [Edge::Box, Edge::Paths(&on)]).unwrap();
        assert!(near(begin, (4.0, y)) && near(end, (5.0 + rise, y)), "rise {rise}: {begin:?} {end:?}");
        // From the diamond to the box.
        let (begin, end) = ends(b, a, [Edge::Paths(&on), Edge::Box]).unwrap();
        assert!(near(begin, (5.0 + rise, y)) && near(end, (4.0, y)), "rise {rise}, back: {begin:?} {end:?}");
        // The diamond to the left: onto its lower right side.
        let left = boxed(0.0, 6.0 + rise, 2.0, 1.0);
        let on = diamond(left);
        let (begin, end) = ends(a, left, [Edge::Box, Edge::Paths(&on)]).unwrap();
        assert!(near(begin, (2.0, y)) && near(end, (1.0 - rise, y)), "rise {rise}, to the left: {begin:?} {end:?}");
        // The diamond below, a little to the right: the leg upright at the middle of x 2 + rise to 4, onto the diamond's upper left side.
        let below = boxed(3.0 + rise, 3.0, 2.0, 1.0);
        let (x, on) = (3.0 + rise / 2.0, diamond(below));
        let (begin, end) = ends(a, below, [Edge::Box, Edge::Paths(&on)]).unwrap();
        assert!(near(begin, (x, 5.5)) && near(end, (x, 3.5 - rise / 4.0)), "rise {rise}, below: {begin:?} {end:?}");
    }
}

#[test]
fn a_leg_ends_on_a_circle_beside_a_box_at_each_height() {
    let a = boxed(3.0, 6.0, 2.0, 1.0);
    for step in 0..=4 {
        let rise = f64::from(step) / 10.0;
        let b = boxed(6.0, 6.0 + rise, 1.0, 1.0);
        let (y, on) = (6.0 + rise / 2.0, circle(b));
        let x = 6.0 - (0.25 - (rise / 2.0) * (rise / 2.0)).sqrt();
        let (begin, end) = ends(a, b, [Edge::Box, Edge::Paths(&on)]).unwrap();
        assert!(near(begin, (4.0, y)) && near(end, (x, y)), "rise {rise}: {begin:?} {end:?}");
        assert!(((end.0 - 6.0).hypot(end.1 - 6.0 - rise) - 0.5).abs() <= 1.0e-6, "rise {rise}: {end:?} is on the circle");
        let (begin, end) = ends(b, a, [Edge::Paths(&on), Edge::Box]).unwrap();
        assert!(near(begin, (x, y)) && near(end, (4.0, y)), "rise {rise}, back: {begin:?} {end:?}");
    }
}

#[test]
fn a_leg_ends_on_a_triangle_beside_a_box_at_each_height() {
    let a = boxed(3.0, 6.0, 2.0, 1.0);
    for step in 0..=4 {
        let rise = f64::from(step) / 10.0;
        // Its left side climbs from (5, 5.5 + rise) to (6, 6.5 + rise): the leg meets it as far in as it is up, at most a quarter of the box's width.
        let b = boxed(6.0, 6.0 + rise, 2.0, 1.0);
        let (y, on) = (6.0 + rise / 2.0, triangle(b));
        let (begin, end) = ends(a, b, [Edge::Box, Edge::Paths(&on)]).unwrap();
        assert!(near(begin, (4.0, y)) && near(end, (5.5 - rise / 2.0, y)), "rise {rise}: {begin:?} {end:?}");
    }
}

#[test]
fn a_middle_line_that_runs_too_deep_gives_way_to_the_line_through_a_corner_of_the_outline() {
    // A triangle pointing left, its point at (3, 0.4) low on its box's left side; the box shares y 0 to 1.8 with a tall box to the left. Through the middle, y 0.9, the leg
    // would end 0.625 in inside a box 2 in wide; through the point it ends on the box side.
    let (a, b) = (((0.0, -1.0), (2.0, 1.8)), ((3.0, 0.0), (5.0, 2.0)));
    let on = vec![polygon(&[(3.0, 0.4), (5.0, 2.0), (5.0, 0.0)])];
    assert_eq!(ends(a, b, [Edge::Box, Edge::Paths(&on)]), Some(((2.0, 0.4), (3.0, 0.4))));
    // With the tall box to y 1.6, the middle line, y 0.8, ends half an inch in, a quarter of the width: near enough.
    let a = ((0.0, -1.0), (2.0, 1.6));
    let (_, end) = ends(a, b, [Edge::Box, Edge::Paths(&on)]).unwrap();
    assert!(near(end, (3.5, 0.8)), "{end:?}");
}

#[test]
fn outlines_no_line_of_the_stretch_meets_near_their_sides_leave_the_ends_to_the_rules_of_boxes_that_overlap() {
    let a = boxed(3.0, 6.0, 2.0, 1.0);
    // A triangle pointing down and raised 0.4 in: the stretch holds only its narrow foot.
    let b = boxed(6.0, 6.4, 2.0, 1.0);
    let down = vec![polygon(&[(5.0, 6.9), (7.0, 6.9), (6.0, 5.9)])];
    assert_eq!(ends(a, b, [Edge::Box, Edge::Paths(&down)]), None);
    // A diamond raised 0.9 in: the stretch is the tenth of an inch at its bottom corner.
    let b = boxed(6.0, 6.9, 2.0, 1.0);
    let on = diamond(b);
    assert_eq!(ends(a, b, [Edge::Box, Edge::Paths(&on)]), None);
    // A circle in the top of a tall box, which the middle line passes below.
    let b = ((5.0, 5.0), (7.0, 9.0));
    let high = circle(((5.0, 7.0), (7.0, 9.0)));
    assert_eq!(ends(a, b, [Edge::Box, Edge::Paths(&high)]), None);
}

#[test]
#[expect(clippy::cast_precision_loss, reason = "the comb's tooth index is within MAX_PIECES and exact in f64")]
fn the_pieces_a_leg_looks_at_are_counted_and_bounded() {
    let (a, b) = (boxed(3.0, 6.0, 2.0, 1.0), boxed(6.0, 6.2, 2.0, 1.0));
    let (pa, pb) = (rectangle(a), diamond(b));
    let mut work = Work::default();
    assert!(on_outlines(a, b, [Edge::Paths(&pa), Edge::Paths(&pb)], &mut work).is_some());
    assert_eq!(work.pieces, 8, "the middle line against the four sides of each");
    // A comb of the most pieces whose teeth lie deep inside the box, with a corner on every line of the stretch: every line is tried and none is taken.
    let b = ((5.0, 0.0), (7.0, 12.0));
    let mut teeth: Vec<P> = vec![(7.0, 0.0), (7.0, 12.0)];
    let count = MAX_PIECES / 2 - 2;
    for i in 0..=count {
        let y = 12.0 - 12.0 * (i as f64) / (count as f64);
        teeth.push((6.9, y));
        teeth.push((6.95, y));
    }
    let comb = vec![polygon(&teeth)];
    let a = ((0.0, 0.0), (2.0, 12.0));
    let mut work = Work::default();
    assert_eq!(on_outlines(a, b, [Edge::Box, Edge::Paths(&comb)], &mut work), None);
    assert!(work.pieces <= MAX_TRIED, "{} pieces", work.pieces);
    assert!(work.pieces > MAX_LINES * comb[0].segments().count(), "{} pieces: every line was tried", work.pieces);
}
