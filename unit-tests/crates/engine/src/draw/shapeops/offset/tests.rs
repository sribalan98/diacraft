use super::*;

impl Meter {
    /// The meter of one section alone: all of the work is its.
    fn alone(runs: &[Run]) -> Meter {
        Meter::of(std::iter::once(runs))
    }
}

fn p(x: f64, y: f64) -> Point {
    Point::new(x, y)
}

/// The sides of one section's runs, all the library's work for them.
fn sides(runs: &[Run], distance: f64) -> Result<Sides, Problem> {
    super::sides(runs, distance, &Meter::alone(runs))
}

fn line(a: (f64, f64), b: (f64, f64)) -> Run {
    Run { start: p(a.0, a.1), segs: vec![Seg::Line(p(b.0, b.1))] }
}

fn square(x0: f64, y0: f64, x1: f64, y1: f64) -> Run {
    Run { start: p(x0, y0), segs: vec![Seg::Line(p(x1, y0)), Seg::Line(p(x1, y1)), Seg::Line(p(x0, y1)), Seg::Line(p(x0, y0))] }
}

fn corners(run: &Run) -> Vec<(f64, f64)> {
    let mut out = vec![(run.start.x, run.start.y)];
    out.extend(run.segs.iter().map(|s| (s.end().x, s.end().y)));
    out
}

fn near(got: &[(f64, f64)], want: &[(f64, f64)]) -> bool {
    got.len() == want.len() && got.iter().zip(want).all(|(g, w)| (g.0 - w.0).abs() < 1e-6 && (g.1 - w.1).abs() < 1e-6)
}

#[test]
fn a_line_has_a_side_on_its_left_and_one_on_its_right_each_running_the_way_it_runs() {
    // The line (3, 3) to (6, 6) at 2.
    let both = sides(&[line((3.0, 3.0), (6.0, 6.0))], 2.0).unwrap();
    assert_eq!((both.first.len(), both.second.len()), (1, 1));
    // Two along the normal of a line at 45 degrees is 1.4142... in each axis.
    let a = std::f64::consts::SQRT_2;
    assert!(near(&corners(&both.first[0]), &[(3.0 - a, 3.0 + a), (6.0 - a, 6.0 + a)]), "{:?}", corners(&both.first[0]));
    assert!(near(&corners(&both.second[0]), &[(3.0 + a, 3.0 - a), (6.0 + a, 6.0 - a)]), "{:?}", corners(&both.second[0]));
    // The other way along the line, the left is the other side.
    let back = sides(&[line((6.0, 6.0), (3.0, 3.0))], 2.0).unwrap();
    assert!(near(&corners(&back.first[0]), &[(6.0 + a, 6.0 - a), (3.0 + a, 3.0 - a)]), "{:?}", corners(&back.first[0]));
}

#[test]
fn a_square_has_a_square_outside_it_and_one_inside_and_an_inner_side_that_vanishes_is_not_made() {
    // V22.
    let s = sides(&[square(0.0, 0.0, 2.0, 2.0)], 0.5).unwrap();
    assert_eq!((s.first.len(), s.second.len()), (1, 1));
    let bounds = |r: &Run| r.bounds();
    let (outer, inner) = (bounds(&s.first[0]), bounds(&s.second[0]));
    assert!((outer.x0 + 0.5).abs() < 1e-6 && (outer.y1 - 2.5).abs() < 1e-6, "{outer:?}");
    assert!((inner.x0 - 0.5).abs() < 1e-6 && (inner.x1 - 1.5).abs() < 1e-6, "{inner:?}");
    assert_eq!(s.first[0].segs.len(), 4, "sharp corners: four edges");
    let s = sides(&[square(0.0, 0.0, 2.0, 2.0)], 1.0).unwrap();
    assert_eq!((s.first.len(), s.second.len()), (1, 0), "at 1 the inner square is a point");
    let s = sides(&[square(0.0, 0.0, 2.0, 2.0)], 5.0).unwrap();
    assert_eq!((s.first.len(), s.second.len()), (1, 0), "a distance larger than the shape: the outer side only");
}

#[test]
fn a_corner_is_mitred_up_to_four_times_the_distance_and_bevelled_past_it() {
    // An open path with a corner of interior angle `a`: its two sides, the one on the outside of the turn has the mitre (or the bevel).
    let corner_of = |degrees: f64| {
        let a = degrees.to_radians();
        Run { start: p(0.0, 0.0), segs: vec![Seg::Line(p(10.0, 0.0)), Seg::Line(p(10.0 - 10.0 * a.cos(), 10.0 * a.sin()))] }
    };
    let vertices_of_sides = |degrees: f64| {
        let s = sides(&[corner_of(degrees)], 0.5).unwrap();
        s.first[0].segs.len() + s.second[0].segs.len()
    };
    // Interior angle 40 degrees: tip at 0.5 / sin 20 = 1.46 from the corner, under 4 times the distance (2): mitred, so each side has two segments.
    assert_eq!(vertices_of_sides(40.0), 4);
    // 20 degrees: the tip would be at 0.5 / sin 10 = 2.88, which is past 4 times 0.5 = 2: bevelled, one more segment on the outer side.
    assert_eq!(vertices_of_sides(20.0), 5);
    // The limit is at sin (a / 2) = 1/4, about 28.96 degrees.
    assert_eq!(vertices_of_sides(28.0), 5);
    assert_eq!(vertices_of_sides(30.0), 4);
}

#[test]
fn a_curve_has_sides_that_are_curves_a_distance_from_it_within_a_ten_thousandth() {
    let curve = Run { start: p(0.0, 0.0), segs: vec![Seg::Cubic(p(1.0, 2.0), p(3.0, 2.0), p(4.0, 0.0))] };
    let s = sides(std::slice::from_ref(&curve), 0.25).unwrap();
    assert_eq!((s.first.len(), s.second.len()), (1, 1));
    let spine = curve.path();
    for side in [&s.first[0], &s.second[0]] {
        assert!(side.segs.iter().any(|seg| matches!(seg, Seg::Cubic(..))), "a curve stays a curve");
        let drawn = side.path();
        for seg in drawn.segments() {
            for k in 0..=20 {
                let at = kurbo::ParamCurve::eval(&seg, f64::from(k) / 20.0);
                let nearest = spine.segments().map(|sp| kurbo::ParamCurveNearest::nearest(&sp, at, 1e-9).distance_sq.sqrt()).fold(f64::MAX, f64::min);
                assert!((nearest - 0.25).abs() < 1.0e-4, "{nearest} at {at:?}");
            }
        }
    }
}

#[test]
fn a_path_that_crosses_itself_is_refused_in_words_for_want_of_a_ring_to_cut() {
    let eight = Run { start: p(0.0, 0.0), segs: vec![Seg::Line(p(2.0, 2.0)), Seg::Line(p(2.0, 0.0)), Seg::Line(p(0.0, 2.0))] };
    let error = sides(&[eight], 0.1).unwrap_err();
    assert!(!error.bad_params && error.message.contains("cannot make the two sides"), "{error:?}");
}

/// A star of `n` vertices on a circle of radius 5, each joined to the one `step` places on, as a closed run.
#[expect(clippy::cast_precision_loss, reason = "the star's vertex index and count are small counts, exact in f64")]
fn star(n: usize, step: usize) -> Run {
    let at = |i: usize| {
        let a = std::f64::consts::TAU * ((step * i) % n) as f64 / n as f64;
        p(5.0 * a.cos(), 5.0 * a.sin())
    };
    Run { start: at(0), segs: (1..=n).map(|i| Seg::Line(at(i))).collect() }
}

#[test]
#[expect(clippy::cast_precision_loss, reason = "the open run's segment index is a small count up to 500,000, exact in f64")]
fn the_librarys_work_for_a_command_is_one_limit_shared_among_its_calls_in_proportion_to_their_segments() {
    let open = |n: usize| Run { start: p(0.0, 0.0), segs: (1..=n).map(|i| Seg::Line(p(i as f64, 0.0))).collect() };
    let sweep_work = |m: &Meter, segments: usize| m.limits(segments).sweep_work;
    // One call takes all of it, whatever its size.
    let one = Meter::alone(&[open(1_000)]);
    assert_eq!(sweep_work(&one, 1_000), MAX_SWEEP_WORK);
    // Two open runs of 1,000 and 3,000 segments: a quarter and three quarters.
    let two = Meter::of([&[open(1_000)][..], &[open(3_000)][..]].into_iter());
    assert_eq!(sweep_work(&two, 1_000), MAX_SWEEP_WORK / 4);
    assert_eq!(sweep_work(&two, 3_000), MAX_SWEEP_WORK / 4 * 3);
    // A closed section is three calls (the rings together, grown, shrunk): rings of 1,002 segments in all weigh 3,006 beside an open run of 1,002, and each of the four
    // calls has a quarter.
    let ring = Run { start: p(0.0, 0.0), segs: vec![Seg::Line(p(1.0, 0.0)), Seg::Line(p(1.0, 1.0)), Seg::Line(p(0.0, 0.0))] };
    let rings: Vec<Run> = (0..334).map(|_| ring.clone()).collect();
    let mixed = Meter::of([&rings[..], &[open(1_002)][..]].into_iter());
    assert_eq!(mixed.weight, 334 * 3 * 3 + 1_002);
    assert_eq!(sweep_work(&mixed, 1_002), MAX_SWEEP_WORK / 4, "the open run's call: 1,002 of 4,008");
    assert_eq!(sweep_work(&mixed, 334 * 3), MAX_SWEEP_WORK / 4, "each of the three calls of the rings: 1,002 of 4,008");
    // The shares of all the calls come to no more than the limit of one call (up to the floor of each).
    let total: u64 = [1_000_usize, 3_000].iter().map(|n| sweep_work(&two, *n)).sum();
    assert!(total <= MAX_SWEEP_WORK, "{total}");
    // A call that is nothing beside the others is given the floor, which the library does not meter below: never nothing, and never more than a call's limit.
    let tiny = Meter::of([&[open(1)][..], &[open(500_000)][..]].into_iter());
    assert_eq!(sweep_work(&tiny, 1), LEAST_SHARE);
    assert!(sweep_work(&tiny, 500_000) <= MAX_SWEEP_WORK);
    assert_eq!(sweep_work(&Meter { weight: 0 }, 7), MAX_SWEEP_WORK, "no segments at all is a call alone");
}

#[test]
fn a_star_that_crosses_itself_in_very_many_places_is_refused_in_words_and_one_that_does_not_cross_is_not() {
    // A star of 1,001 vertices crosses itself in 500,000 places: it is under the library's count of the places where its lines may cross and over the work a sweep of it
    // may do, so the sweep stops at its limit and the call is refused, in words. The same path open has the same crossings.
    let closed = star(1_001, 500);
    let error = sides(std::slice::from_ref(&closed), 0.25).unwrap_err();
    assert!(!error.bad_params && error.message.contains("too many path elements"), "{error:?}");
    let mut open = closed.clone();
    open.segs.pop();
    assert!(sides(&[open], 0.25).is_err());
    // A path that does not cross itself is no matter how long it is.
    assert!(sides(&[star(1_000, 1)], 0.25).is_ok(), "a polygon of 1,000 vertices crosses nowhere");
}

#[test]
#[expect(clippy::cast_precision_loss, reason = "the pentagram's five vertex indices are exact in f64")]
fn a_single_ring_that_crosses_itself_is_one_fill_by_the_odd_crossings_rule_with_its_middle_a_hole() {
    // A pentagram drawn in one ring: the pentagon in its middle is crossed twice, so by it is a hole, and the offset outwards has the star's outline and the
    // hole, which the non-zero rule would have filled (one boundary).
    let star = |k: usize| {
        let at = |i: usize| {
            let a = std::f64::consts::FRAC_PI_2 + std::f64::consts::TAU * (2 * i % 5) as f64 / 5.0;
            p(a.cos(), a.sin())
        };
        Run { start: at(0), segs: (1..=k).map(|i| Seg::Line(at(i))).collect() }
    };
    let pentagram = star(5);
    assert!(pentagram.closed());
    let sides = sides(&[pentagram], 0.02).unwrap();
    assert_eq!(sides.first.len(), 2, "the outline and the hole in the middle: {:?}", sides.first.iter().map(|r| r.segs.len()).collect::<Vec<_>>());
    let holes = sides.first.iter().filter(|r| r.bounds().width() < 1.0).count();
    assert_eq!(holes, 1, "one of the two is the small pentagon of the middle");
}

#[test]
fn a_hairpin_whose_sides_meet_is_refused_and_one_that_is_wide_enough_is_not() {
    let hairpin = |gap: f64| Run { start: p(0.0, 0.0), segs: vec![Seg::Line(p(4.0, 0.0)), Seg::Line(p(4.0, gap)), Seg::Line(p(0.0, gap))] };
    // Refused because the caps' corners are not in the ring (worked at 1,000 times, the nearest node to one is 300 away and a corner is within half of one), and not for
    // want of caps to cut.
    let error = sides(&[hairpin(0.3)], 0.5).unwrap_err();
    assert!(!error.bad_params && error.message.contains("path that bends so hard that its two sides meet"), "{error:?}");
    let ok = sides(&[hairpin(3.0)], 0.5).unwrap();
    assert_eq!((ok.first.len(), ok.second.len()), (1, 1));
}

#[test]
fn closed_runs_of_one_section_are_offset_together_so_a_hole_shrinks_and_each_open_run_is_its_own() {
    // A square with a hole: the outer side grows, and the hole shrinks (together one fill), where each ring offset alone would grow.
    let ring_with_hole = [square(0.0, 0.0, 6.0, 6.0), square(2.0, 2.0, 4.0, 4.0)];
    let s = sides(&ring_with_hole, 0.5).unwrap();
    assert_eq!(s.first.len(), 2, "the outer ring and the hole, as one fill's boundary");
    let hole = s.first.iter().map(Run::bounds).find(|b| b.width() < 3.0).unwrap();
    assert!((hole.width() - 1.0).abs() < 1e-6, "the hole is 2 across less 0.5 each side: {hole:?}");
    let open_and_closed = sides(&[square(0.0, 0.0, 2.0, 2.0), line((5.0, 0.0), (8.0, 0.0))], 0.25).unwrap();
    assert_eq!((open_and_closed.first.len(), open_and_closed.second.len()), (2, 2));
    assert!(open_and_closed.first[0].closed() && !open_and_closed.first[1].closed());
}

/// A ring of the nodes at these points, every edge a straight one.
fn ring_of(points: &[(f64, f64)]) -> Loop {
    Loop { nodes: points.iter().map(|(x, y)| super::super::rows::Node { p: p(*x, *y), out: Edge::Line }).collect() }
}

#[test]
fn a_ring_is_cut_at_its_caps_whichever_way_round_it_runs() {
    // A strip along the x axis from the start (0, 0) to the end (4, 0), 1 each side: A0 (0, 1), B0 (0, -1), B1 (4, -1), A1 (4, 1), with one vertex in the middle of each
    // long side. Anticlockwise: A0, B0, (2, -1), B1, A1, (2, 1): the start cap is A0 to B0.
    let anticlockwise = ring_of(&[(0.0, 1.0), (0.0, -1.0), (2.0, -1.0), (4.0, -1.0), (4.0, 1.0), (2.0, 1.0)]);
    let (left, right) = cut_at_caps(&anticlockwise, [0, 1, 4, 3]).unwrap();
    assert_eq!(corners(&left), [(0.0, 1.0), (2.0, 1.0), (4.0, 1.0)], "the left side runs the way the path runs");
    assert_eq!(corners(&right), [(0.0, -1.0), (2.0, -1.0), (4.0, -1.0)]);
    // The same strip clockwise: B0, A0 are the start cap, and the sides are walked the other way.
    let clockwise = ring_of(&[(0.0, -1.0), (0.0, 1.0), (2.0, 1.0), (4.0, 1.0), (4.0, -1.0), (2.0, -1.0)]);
    let (left, right) = cut_at_caps(&clockwise, [1, 0, 3, 4]).unwrap();
    assert_eq!(corners(&left), [(0.0, 1.0), (2.0, 1.0), (4.0, 1.0)]);
    assert_eq!(corners(&right), [(0.0, -1.0), (2.0, -1.0), (4.0, -1.0)]);
    // Where the caps are not where the ring turns (a cap node is not next to its other), or a node is two of the four, the ring is not cut.
    assert!(cut_at_caps(&anticlockwise, [0, 2, 4, 3]).is_err(), "A0 and B0 are not next to each other");
    assert!(cut_at_caps(&anticlockwise, [0, 1, 1, 3]).is_err(), "one node for two corners");
    assert!(cut_at_caps(&anticlockwise, [0, 1, 4, 2]).is_err(), "B1 and A1 are not next to each other");
    let mut curved = anticlockwise.clone();
    curved.nodes[0].out = Edge::Cubic(p(0.0, 0.3), p(0.0, -0.3));
    assert!(cut_at_caps(&curved, [0, 1, 4, 3]).is_err(), "a cap is a straight edge");
    let mut curved_end = anticlockwise.clone();
    curved_end.nodes[3].out = Edge::Cubic(p(4.2, -0.5), p(4.2, 0.5));
    assert!(cut_at_caps(&curved_end, [0, 1, 4, 3]).is_err(), "the cap at the end too");
    // The same four refusals for the ring that runs the other way: a cap that is not straight, at the start or the end, and caps that are not each other's neighbours.
    let mut curved = clockwise.clone();
    curved.nodes[0].out = Edge::Cubic(p(-0.2, -0.5), p(-0.2, 0.5));
    assert!(cut_at_caps(&curved, [1, 0, 3, 4]).is_err(), "a cap is a straight edge, clockwise");
    let mut curved_end = clockwise.clone();
    curved_end.nodes[3].out = Edge::Cubic(p(4.2, 0.5), p(4.2, -0.5));
    assert!(cut_at_caps(&curved_end, [1, 0, 3, 4]).is_err(), "the cap at the end too, clockwise");
    assert!(cut_at_caps(&clockwise, [1, 0, 3, 2]).is_err(), "B1 and A1 are not next to each other, clockwise");
    assert!(cut_at_caps(&clockwise, [1, 3, 2, 4]).is_err(), "A0 and B0 are not next to each other, clockwise");
}

#[test]
fn a_walk_round_a_ring_stops_at_its_end_refuses_to_pass_the_nodes_it_must_avoid_and_may_end_on_one() {
    let ring = ring_of(&[(0.0, 0.0), (1.0, 0.0), (2.0, 0.0), (3.0, 0.0), (4.0, 0.0), (5.0, 0.0)]);
    let forward = walk(&ring, 0, 3, true, [4, 5]).unwrap();
    assert_eq!(corners(&forward), [(0.0, 0.0), (1.0, 0.0), (2.0, 0.0), (3.0, 0.0)]);
    let back = walk(&ring, 0, 4, false, [1, 2]).unwrap();
    assert_eq!(corners(&back), [(0.0, 0.0), (5.0, 0.0), (4.0, 0.0)], "back from 0 by 5 to 4");
    assert!(walk(&ring, 0, 3, true, [2, 5]).is_none(), "it passes 2");
    assert!(walk(&ring, 0, 3, false, [5, 1]).is_none(), "back from 0 it meets 5 first");
    assert!(walk(&ring, 0, 3, true, [3, 5]).is_some(), "the end may be a node that is avoided: it is where the walk comes to");
    assert_eq!(walk(&ring, 2, 2, true, [0, 1]).map(|run| run.segs.len()), Some(0), "from a node to itself is no step");
    // A curved edge is walked as its cubic, and back as the cubic turned round.
    let mut curved = ring.clone();
    curved.nodes[1].out = Edge::Cubic(p(1.2, 1.0), p(1.8, 1.0));
    assert_eq!(walk(&curved, 0, 2, true, [4, 5]).unwrap().segs[1], Seg::Cubic(p(1.2, 1.0), p(1.8, 1.0), p(2.0, 0.0)));
    assert_eq!(walk(&curved, 2, 0, false, [4, 5]).unwrap().segs[0], Seg::Cubic(p(1.8, 1.0), p(1.2, 1.0), p(1.0, 0.0)));
}

#[test]
fn a_region_of_less_than_a_hundred_millionth_is_not_made_and_one_of_more_is() {
    // A square inset by 1 on a side of 2.00005 leaves a square 0.00005 across (area 2.5E-9) and on 2.0002 one of 0.0002 across (area 4E-8): R46 drops the first.
    let tiny = sides(&[square(0.0, 0.0, 2.000_05, 2.000_05)], 1.0).unwrap();
    assert_eq!((tiny.first.len(), tiny.second.len()), (1, 0), "{:?}", tiny.second);
    let small = sides(&[square(0.0, 0.0, 2.000_2, 2.000_2)], 1.0).unwrap();
    assert_eq!((small.first.len(), small.second.len()), (1, 1));
    let area = small.second[0].path().area().abs();
    assert!((area - 4.0e-8).abs() < 1e-9, "{area}");
}

#[test]
fn a_run_that_goes_nowhere_has_no_sides() {
    let none = sides(&[Run { start: p(1.0, 1.0), segs: vec![] }], 0.5).unwrap();
    assert_eq!((none.first.len(), none.second.len()), (0, 0));
}

#[test]
fn the_directions_a_path_leaves_and_arrives_in_are_the_tangents_and_a_zero_handle_looks_to_the_next_point() {
    let mut path = BezPath::new();
    path.move_to((0.0, 0.0));
    path.curve_to((0.0, 0.0), (3.0, 0.0), (3.0, 3.0));
    let (first, last) = end_directions(&path).unwrap();
    assert!((first.x - 1.0).abs() < 1e-12 && first.y.abs() < 1e-12, "{first:?}: the first handle is nothing, so the second point");
    assert!(last.x.abs() < 1e-12 && (last.y - 1.0).abs() < 1e-12, "{last:?}");
    let mut point = BezPath::new();
    point.move_to((1.0, 1.0));
    point.line_to((1.0, 1.0));
    assert!(end_directions(&point).is_none());
    assert!(end_directions(&BezPath::new()).is_none());
}

#[test]
fn a_distance_is_in_the_runs_own_units_whatever_the_scale_the_library_works_at() {
    // The same square at a hundredth of the size and a hundred times it, offset by a share of its side.
    for k in [0.01, 1.0, 100.0] {
        let s = sides(&[square(0.0, 0.0, 2.0 * k, 2.0 * k)], 0.5 * k).unwrap();
        let outer = s.first[0].bounds();
        assert!((outer.x0 + 0.5 * k).abs() < 1e-6 * k.max(1.0), "{k}: {outer:?}");
    }
}
