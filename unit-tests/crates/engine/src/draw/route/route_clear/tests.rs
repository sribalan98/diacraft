use super::*;

/// Whether the segment `a` to `b` goes into the box (Cyrus and Beck's clipping against its four sides, each moved in by [`INSET`]).
fn enters(a: P, b: P, quad: &Quad) -> bool {
    enters_beyond(a, b, quad, 0.0)
}

/// A box from its lower-left corner and size, counterclockwise.
fn rect(x: f64, y: f64, w: f64, h: f64) -> Quad {
    [(x, y), (x + w, y), (x + w, y + h), (x, y + h)]
}

fn leg_enters(points: &[P], quad: &Quad) -> bool {
    points.windows(2).any(|w| enters(w[0], w[1], quad))
}

#[test]
fn a_segment_into_a_box_enters_it_and_one_along_its_edge_or_beside_it_does_not() {
    let q = rect(0.0, 0.0, 2.0, 1.0);
    assert!(enters((-1.0, 0.5), (3.0, 0.5), &q), "through");
    assert!(enters((1.0, 0.5), (1.0, 5.0), &q), "from inside, out");
    assert!(enters((-1.0, 0.99), (0.5, 0.99), &q), "into a corner");
    assert!(!enters((-1.0, 0.0), (3.0, 0.0), &q), "along the lower edge");
    assert!(!enters((0.0, -1.0), (0.0, 3.0), &q), "along the left edge");
    assert!(!enters((-1.0, 1.5), (3.0, 1.5), &q), "above");
    assert!(!enters((2.0, 0.5), (5.0, 0.5), &q), "leaving by the right edge, starting on it");
    assert!(!enters((-1.0, 0.5), (0.0, 0.5), &q), "ending on the left edge");
    // The same box the other way round.
    let reversed = [q[3], q[2], q[1], q[0]];
    assert!(enters((-1.0, 0.5), (3.0, 0.5), &reversed));
    assert!(!enters((-1.0, 1.5), (3.0, 1.5), &reversed));
    // A box of no area is nothing to enter.
    assert!(!enters((-1.0, 0.0), (3.0, 0.0), &[(0.0, 0.0); 4]));
}

#[test]
fn a_turned_box_is_the_diamond_it_is_and_not_the_box_that_holds_it() {
    let diamond = [(1.0, 0.0), (2.0, 1.0), (1.0, 2.0), (0.0, 1.0)];
    assert!(enters((-1.0, 1.0), (1.0, 1.0), &diamond));
    // Past a corner of the holding box, outside the diamond.
    assert!(!enters((-1.0, 0.2), (3.0, 0.2), &[(0.0, 0.0), (0.4, 0.0), (0.4, 0.1), (0.0, 0.1)]));
    assert!(!enters((-1.0, 0.1), (0.5, 0.1), &diamond), "left of the slope at this height");
    assert!(enters((-1.0, 0.1), (3.0, 0.1), &diamond), "across the lower point");
    assert!(!enters((-1.0, -0.1), (3.0, -0.1), &diamond), "under the lower point");
}

#[test]
fn a_route_that_enters_no_box_is_the_plain_route() {
    let (a, b) = (rect(-0.75, -0.5, 1.5, 1.0), rect(3.25, -0.5, 1.5, 1.0));
    let plain = route::route((0.75, 0.0), Some(Dir::Right), (3.25, 0.0), Some(Dir::Left), None);
    assert_eq!(route_clear((0.75, 0.0), Some(Dir::Right), (3.25, 0.0), Some(Dir::Left), Some(&a), Some(&b), None), plain);
    // No boxes at all: the plain route for every pair of ends.
    for bd in [None, Some(Dir::Up), Some(Dir::Left)] {
        for ed in [None, Some(Dir::Right), Some(Dir::Down)] {
            assert_eq!(route_clear((0.0, 0.0), bd, (3.0, 2.0), ed, None, None, None), route::route((0.0, 0.0), bd, (3.0, 2.0), ed, None));
        }
    }
}

#[test]
fn two_points_facing_out_of_the_far_side_go_round_the_shape_by_a_standoff_past_it() {
    // The begin shape's right point (0.75, 0) and the end shape's right point (4.75, 0): both face right, the end shape in the way.
    let (a, b) = (rect(-0.75, -0.5, 1.5, 1.0), rect(3.25, -0.5, 1.5, 1.0));
    let r = route_clear((0.75, 0.0), Some(Dir::Right), (4.75, 0.0), Some(Dir::Right), Some(&a), Some(&b), None);
    assert!(!leg_enters(&r, &a) && !leg_enters(&r, &b), "{r:?}");
    assert_eq!(r.first(), Some(&(0.75, 0.0)));
    assert_eq!(r.last(), Some(&(4.75, 0.0)));
    assert_eq!(r[1], (1.0, 0.0), "it leaves to the right: {r:?}");
    assert_eq!(r[r.len() - 2], (5.0, 0.0), "and arrives from the right: {r:?}");
    let length: f64 = r.windows(2).map(|w| (w[1].0 - w[0].0).abs() + (w[1].1 - w[0].1).abs()).sum();
    assert!((length - 6.0).abs() < 1e-9, "{length}: {r:?}");
    assert!(r.iter().any(|p| (p.1 - 0.75).abs() < 1e-9 || (p.1 + 0.75).abs() < 1e-9), "a standoff past the top or the bottom: {r:?}");
}

#[test]
fn the_shorter_side_is_the_one_taken() {
    let (a, b) = (rect(-0.75, -0.3, 1.5, 1.0), rect(3.25, -0.5, 1.5, 1.0));
    // The begin is at 0.2, above the middle of the end shape: over is shorter than under.
    let over = route_clear((0.75, 0.2), Some(Dir::Right), (4.75, 0.0), Some(Dir::Right), Some(&a), Some(&b), None);
    assert!(over.iter().any(|p| p.1 > 0.5), "{over:?}");
    let (a, b) = (rect(-0.75, -0.7, 1.5, 1.0), rect(3.25, -0.5, 1.5, 1.0));
    let under = route_clear((0.75, -0.2), Some(Dir::Right), (4.75, 0.0), Some(Dir::Right), Some(&a), Some(&b), None);
    assert!(under.iter().any(|p| p.1 < -0.5), "{under:?}");
}

#[test]
fn an_end_inside_its_own_box_or_leaving_it_inwards_has_no_box_to_leave() {
    let (a, b) = (rect(-0.75, -0.5, 1.5, 1.0), rect(3.25, -0.5, 1.5, 1.0));
    // A point at the middle of the begin shape: the begin box is no obstacle, the route is the plain one.
    let plain = route::route((0.0, 0.0), Some(Dir::Right), (3.25, 0.0), Some(Dir::Left), None);
    assert_eq!(route_clear((0.0, 0.0), Some(Dir::Right), (3.25, 0.0), Some(Dir::Left), Some(&a), Some(&b), None), plain);
    // A point on the right edge that faces left, into the shape.
    let into = route::route((0.75, 0.0), Some(Dir::Left), (3.25, 0.0), Some(Dir::Left), None);
    assert_eq!(route_clear((0.75, 0.0), Some(Dir::Left), (3.25, 0.0), Some(Dir::Left), Some(&a), Some(&b), None), into);
}

#[test]
fn when_nothing_is_clear_the_plain_route_stands() {
    // The end shape holds the begin point's standoff and the shapes overlap: every candidate enters a box.
    let (a, b) = (rect(0.0, -0.5, 4.0, 1.0), rect(1.0, -0.5, 4.0, 1.0));
    let plain = route::route((4.0, 0.0), Some(Dir::Right), (5.0, 0.0), Some(Dir::Right), None);
    let r = route_clear((4.0, 0.0), Some(Dir::Right), (5.0, 0.0), Some(Dir::Right), Some(&a), Some(&b), None);
    assert!(r.len() >= 2 && r.len() <= route::MAX_POINTS);
    assert!(r == plain || (!leg_enters(&r, &a) || !leg_enters(&r, &b)), "{r:?}");
}

#[test]
fn hostile_numbers_do_not_panic_or_grow() {
    let q = rect(0.0, 0.0, 1.0, 1.0);
    for bad in [f64::NAN, f64::INFINITY, -f64::INFINITY, 1.0e300, -1.0e300] {
        let r = route_clear((bad, 0.0), Some(Dir::Right), (0.0, bad), Some(Dir::Up), Some(&q), Some(&q), None);
        assert!(r.len() <= route::MAX_POINTS);
        let r = route_clear(
            (0.0, 0.5),
            Some(Dir::Right),
            (2.0, 0.5),
            Some(Dir::Right),
            Some(&[(bad, 0.0), (1.0, bad), (0.0, 1.0), (bad, bad)]),
            None,
            None,
        );
        assert!(r.len() <= route::MAX_POINTS);
    }
}

#[test]
fn every_candidate_for_every_layout_is_flat_of_flaws_or_the_plain_route() {
    // A grid of ends round two boxes: a clear route is flawless and enters neither box, or no clear route exists and the plain one is returned.
    let (a, b) = (rect(-0.75, -0.5, 1.5, 1.0), rect(3.25, -0.5, 1.5, 1.0));
    let dirs = [Dir::Right, Dir::Up, Dir::Left, Dir::Down];
    let begins = [(0.75, 0.0), (0.0, 0.5), (-0.75, 0.0), (0.0, -0.5)];
    let ends = [(4.75, 0.0), (4.0, 0.5), (3.25, 0.0), (4.0, -0.5)];
    let mut detoured = 0;
    for (i, &bp) in begins.iter().enumerate() {
        for (j, &ep) in ends.iter().enumerate() {
            let r = route_clear(bp, Some(dirs[i]), ep, Some(dirs[j]), Some(&a), Some(&b), None);
            assert!((2..=route::MAX_POINTS).contains(&r.len()), "{r:?}");
            let plain = route::route(bp, Some(dirs[i]), ep, Some(dirs[j]), None);
            if r != plain {
                detoured += 1;
                assert_eq!(flaws(&r), 0, "{r:?}");
                assert!(!leg_enters(&r, &a) && !leg_enters(&r, &b), "{r:?}");
                assert!(dot(sub(r[1], r[0]), dirs[i].vector()) > 0.0, "it leaves along the direction: {r:?}");
            }
        }
    }
    assert!(detoured > 0);
}

/// A route crosses a shape it is glued to when a leg goes into the box of the shape at an end, and a route round it does not.
#[test]
fn a_route_crosses_a_glued_shape_when_a_leg_goes_into_its_box() {
    let (a, b) = (rect(0.0, 0.0, 2.0, 1.0), rect(5.0, 0.0, 2.0, 1.0));
    let (begin, end) = ((2.0, 0.5), (5.0, 0.5));
    let crosses_by = |points: &[P]| crosses(points, begin, Some(Dir::Right), end, Some(Dir::Left), Some(&a), Some(&b));
    assert!(!crosses_by(&[begin, end]), "a leg between the two boxes");
    assert!(!crosses_by(&[begin, (3.0, 0.5), (3.0, 3.0), (4.5, 3.0), (4.5, 0.5), end]), "round the top of both");
    assert!(crosses_by(&[begin, (3.0, 0.5), (3.0, 3.0), (6.0, 3.0), (6.0, 0.5), end]), "the last leg runs back through the second box");
    assert!(crosses_by(&[begin, (1.0, 0.5), (1.0, 3.0), (5.0, 3.0), (5.0, 0.5), end]), "the first leg goes back into the first box");
    // A box an end is inside of is no obstacle (as in `route_clear`), a route of one point or an end that is not a number has none to cross, and no box is no crossing.
    assert!(!crosses(&[begin, end], (1.0, 0.5), Some(Dir::Right), end, Some(Dir::Left), Some(&a), None));
    assert!(!crosses(&[begin], begin, None, end, None, Some(&a), Some(&b)));
    assert!(!crosses(&[begin, end], (f64::NAN, 0.5), None, end, None, Some(&a), Some(&b)));
    assert!(!crosses(&[begin, (3.0, 0.5), (3.0, 3.0), (6.0, 3.0), (6.0, 0.5), end], begin, None, end, None, None, None));
}
