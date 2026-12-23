use super::*;

/// Print and Publish of a BPMN draft, 1 by 0.75 in, beside the inclusive gateway, 1 by 0.75 in, sharing an eighth of an inch of height with it.
const PRINT: (f64, f64) = (3.0, 6.5);
const PUBLISH: (f64, f64) = (3.0, 5.25);
const GATEWAY: (f64, f64) = (4.5, 5.875);

/// A box `w` by `h` whose middle is at (`x`, `y`).
fn boxed(x: f64, y: f64, w: f64, h: f64) -> Box2 {
    ((x - w / 2.0, y - h / 2.0), (x + w / 2.0, y + h / 2.0))
}

/// The points of a BPMN task on box `b`, in their rows' order: three on the left side, three on the top, three on the right, three on the bottom, each at a quarter.
fn task_points(((x0, y0), (x1, y1)): Box2) -> Vec<P> {
    let (w, h) = (x1 - x0, y1 - y0);
    let at = |fx: f64, fy: f64| (x0 + fx * w, y0 + fy * h);
    vec![
        at(0.0, 0.25),
        at(0.0, 0.5),
        at(0.0, 0.75),
        at(0.25, 1.0),
        at(0.5, 1.0),
        at(0.75, 1.0),
        at(1.0, 0.75),
        at(1.0, 0.5),
        at(1.0, 0.25),
        at(0.75, 0.0),
        at(0.5, 0.0),
        at(0.25, 0.0),
    ]
}

/// The points of a BPMN gateway on box `b`, at the corners of its diamond: top, right, bottom, left.
fn corner_points(((x0, y0), (x1, y1)): Box2) -> Vec<P> {
    let (cx, cy) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
    vec![(cx, y1), (x1, cy), (cx, y0), (x0, cy)]
}

#[test]
fn a_task_beside_a_gateway_meets_it_from_the_nearest_point_of_its_side_that_faces_the_gateway_either_way() {
    let gateway = boxed(GATEWAY.0, GATEWAY.1, 1.0, 0.75);
    for (task, from) in [(PRINT, (3.5, 6.3125)), (PUBLISH, (3.5, 5.4375))] {
        let task = boxed(task.0, task.1, 1.0, 0.75);
        let (tp, gp) = (task_points(task), corner_points(gateway));
        assert_eq!(facing_pair(task, gateway, [&tp, &gp]), Some((from, (4.0, 5.875))));
        assert_eq!(facing_pair(gateway, task, [&gp, &tp]), Some(((4.0, 5.875), from)));
    }
}

#[test]
fn boxes_that_share_a_stretch_across_meet_by_their_top_and_bottom_points() {
    let (a, b) = (boxed(1.0, 2.5, 2.0, 1.0), boxed(2.5, 0.5, 2.0, 1.0));
    let (ap, bp) = (corner_points(a), corner_points(b));
    assert_eq!(facing_pair(a, b, [&ap, &bp]), Some(((1.0, 2.0), (2.5, 1.0))));
    assert_eq!(facing_pair(b, a, [&bp, &ap]), Some(((2.5, 1.0), (1.0, 2.0))));
}

#[test]
fn a_shape_with_no_point_gives_the_place_of_its_facing_side_nearest_the_middle_of_the_other_box() {
    // The pair of the test of a triangle pointing down, 0.4 in higher: the places gives two shapes with no point.
    let (a, b) = (boxed(3.0, 6.0, 2.0, 1.0), boxed(6.0, 6.4, 2.0, 1.0));
    assert_eq!(facing_pair(a, b, [&[], &[]]), Some(((4.0, 6.4), (5.0, 6.0))));
    let bp = corner_points(b);
    assert_eq!(facing_pair(a, b, [&[], &bp]), Some(((4.0, 6.4), (5.0, 6.4))));
}

#[test]
fn a_shape_with_no_point_on_its_facing_side_offers_those_not_on_the_side_that_faces_away() {
    let (a, b) = (boxed(3.0, 6.0, 2.0, 1.0), boxed(6.0, 6.4, 2.0, 1.0));
    // Top, bottom and left of `a`: none on its right side, which faces `b`.
    let ap = vec![(3.0, 6.5), (3.0, 5.5), (2.0, 6.0)];
    let bp = corner_points(b);
    assert_eq!(facing_pair(a, b, [&ap, &bp]), Some(((3.0, 6.5), (5.0, 6.4))));
    // Only on the left side of `a`, which faces away: the rule says nothing.
    assert_eq!(facing_pair(a, b, [&[(2.0, 6.0), (2.0, 5.75)], &bp]), None);
}

#[test]
fn equal_pairs_keep_the_first_and_boxes_that_share_nothing_are_not_this_rules() {
    let (a, b) = (boxed(3.0, 6.0, 2.0, 1.0), boxed(6.0, 6.0, 2.0, 1.0));
    // Two points of `b` on its left side, as near the one of `a` as each other: the first row.
    let bp = vec![(5.0, 6.25), (5.0, 5.75)];
    assert_eq!(facing_pair(a, b, [&[(4.0, 6.0)], &bp]), Some(((4.0, 6.0), (5.0, 6.25))));
    let apart = boxed(6.0, 9.0, 2.0, 1.0);
    assert_eq!(facing_pair(a, apart, [&[], &[]]), None);
}
