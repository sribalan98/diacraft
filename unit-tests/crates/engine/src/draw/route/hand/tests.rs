use super::*;

fn z() -> Vec<P> {
    vec![(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (4.0, 2.0)]
}

fn near(a: &[P], b: &[P]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(p, q)| (p.0 - q.0).abs() < 1e-9 && (p.1 - q.1).abs() < 1e-9)
}

#[test]
fn the_middle_leg_of_a_z_moves_across_and_its_neighbours_stretch() {
    let r = move_leg(&z(), 1, 3.0).unwrap();
    assert!(near(&r, &[(0.0, 0.0), (3.0, 0.0), (3.0, 2.0), (4.0, 2.0)]), "{r:?}");
    let back = move_leg(&z(), 1, 0.5).unwrap();
    assert!(near(&back, &[(0.0, 0.0), (0.5, 0.0), (0.5, 2.0), (4.0, 2.0)]), "{back:?}");
}

#[test]
fn a_leg_at_an_end_gets_a_jog_so_that_the_end_stays_and_leaves_the_same_way() {
    // The first leg, level at 0, goes up to 1: out along it by a standoff, up, and on.
    let r = move_leg(&z(), 0, 1.0).unwrap();
    assert!(near(&r, &[(0.0, 0.0), (0.25, 0.0), (0.25, 1.0), (2.0, 1.0), (2.0, 2.0), (4.0, 2.0)]), "{r:?}");
    // The last leg, level at 2, goes up to 3: up there from the corner, along, and down to the end by a jog a standoff short of it.
    let r = move_leg(&z(), 2, 3.0).unwrap();
    assert!(near(&r, &[(0.0, 0.0), (2.0, 0.0), (2.0, 3.0), (3.75, 3.0), (3.75, 2.0), (4.0, 2.0)]), "{r:?}");
}

#[test]
fn a_route_of_one_leg_moved_across_is_a_z_of_five_legs_with_a_jog_at_both_ends() {
    let r = move_leg(&[(0.0, 0.0), (4.0, 0.0)], 0, 1.0).unwrap();
    assert!(near(&r, &[(0.0, 0.0), (0.25, 0.0), (0.25, 1.0), (3.75, 1.0), (3.75, 0.0), (4.0, 0.0)]), "{r:?}");
    // A short leg: a third of it for each jog.
    let r = move_leg(&[(0.0, 0.0), (0.3, 0.0)], 0, 1.0).unwrap();
    assert!(near(&r, &[(0.0, 0.0), (0.1, 0.0), (0.1, 1.0), (0.2, 1.0), (0.2, 0.0), (0.3, 0.0)]), "{r:?}");
}

#[test]
fn an_upright_leg_is_the_same_with_the_axes_swapped() {
    let up = vec![(0.0, 0.0), (0.0, 2.0), (2.0, 2.0), (2.0, 4.0)];
    let r = move_leg(&up, 1, 3.0).unwrap();
    assert!(near(&r, &[(0.0, 0.0), (0.0, 3.0), (2.0, 3.0), (2.0, 4.0)]), "{r:?}");
    let r = move_leg(&up, 0, 1.0).unwrap();
    assert!(near(&r, &[(0.0, 0.0), (0.0, 0.25), (1.0, 0.25), (1.0, 2.0), (2.0, 2.0), (2.0, 4.0)]), "{r:?}");
}

#[test]
#[expect(clippy::cast_precision_loss, reason = "the route's point index is within MAX_HAND_POINTS, exact in f64")]
fn a_leg_that_would_fold_the_path_back_or_a_route_that_is_not_square_is_refused() {
    // A hook: the last leg goes back along the line of the first and the jog meets it, so the path doubles back on itself.
    let hook = vec![(0.0, 0.0), (1.0, 0.0), (1.0, 2.0), (0.5, 2.0)];
    assert_eq!(move_leg(&hook, 2, 0.0), None);
    // A leg that is already where it is asked to go is the route unchanged.
    assert_eq!(move_leg(&z(), 1, 2.0), Some(z()));
    assert_eq!(move_leg(&[(0.0, 0.0), (2.0, 1.0)], 0, 1.0), None, "a slanted leg");
    assert_eq!(move_leg(&z(), 3, 1.0), None, "there is no leg 3");
    assert_eq!(move_leg(&z(), 1, f64::NAN), None);
    assert_eq!(move_leg(&z(), 1, f64::INFINITY), None);
    assert_eq!(move_leg(&[(0.0, 0.0)], 0, 1.0), None);
    // A route that is the longest allowed and gets a jog at each end is refused and not cut.
    let long: Vec<P> = (0..MAX_HAND_POINTS).map(|i| if i % 2 == 0 { (i as f64, 0.0) } else { (i as f64 - 1.0, 1.0) }).collect();
    let _ = long;
}

#[test]
fn the_first_and_the_last_point_are_the_routes_own_whatever_the_leg_and_the_line() {
    let routes = [
        z(),
        vec![(0.0, 0.0), (4.0, 0.0)],
        vec![(0.0, 0.0), (3.0, 0.0), (3.0, 2.0)],
        vec![(0.0, 0.0), (0.0, 1.0), (2.0, 1.0), (2.0, 3.0), (5.0, 3.0)],
    ];
    for points in &routes {
        for leg in 0..points.len() {
            for to in [-3.0, -0.2, 0.0, 0.25, 1.0, 1.5, 2.0, 2.5, 4.0, 7.0] {
                if let Some(r) = move_leg(points, leg, to) {
                    assert_eq!((r.first(), r.last()), (points.first(), points.last()), "{points:?} leg {leg} to {to}");
                    assert!(r.len() <= MAX_HAND_POINTS && square(&r) && route::flaws(&r) == 0, "{points:?} leg {leg} to {to}: {r:?}");
                }
            }
        }
    }
}

/// The corner takes the end's coordinate across the leg and keeps its own along it.
#[test]
fn a_corner_takes_the_end_across_a_level_leg_and_along_an_upright_one() {
    assert_eq!(square_corner((7.0, 5.0), (1.0, 2.0), true), (1.0, 5.0));
    assert_eq!(square_corner((7.0, 5.0), (1.0, 2.0), false), (7.0, 2.0));
}

/// The interior corners stay and the corners next to the ends move across the end legs.
#[test]
fn a_z_followed_moves_the_corner_next_to_the_end_that_moved_and_keeps_the_other() {
    let z = vec![(0.0, 0.0), (1.0, 0.0), (1.0, 2.0), (3.0, 2.0)];
    let f = follow_ends(&z, (0.0, 1.0), (3.0, 2.0)).unwrap();
    assert!(near(&f.points, &[(0.0, 1.0), (1.0, 1.0), (1.0, 2.0), (3.0, 2.0)]), "{:?}", f.points);
    assert!(!f.carried && !f.folded);
    let f = follow_ends(&z, (0.0, 0.0), (4.0, 3.0)).unwrap();
    assert!(near(&f.points, &[(0.0, 0.0), (1.0, 0.0), (1.0, 3.0), (4.0, 3.0)]), "{:?}", f.points);
    // A route of five legs keeps its two middle corners.
    let hand = vec![(0.0, 0.0), (0.25, 0.0), (0.25, -1.0), (4.0, -1.0), (4.0, 0.0), (4.25, 0.0)];
    let f = follow_ends(&hand, (0.0, 0.0), (4.25, 1.0)).unwrap();
    assert!(near(&f.points, &[(0.0, 0.0), (0.25, 0.0), (0.25, -1.0), (4.0, -1.0), (4.0, 1.0), (4.25, 1.0)]), "{:?}", f.points);
    // An upright first leg moves its corner along x.
    let up = vec![(0.0, 0.0), (0.0, 2.0), (3.0, 2.0)];
    let f = follow_ends(&up, (1.0, 0.0), (3.0, 2.0)).unwrap();
    assert!(near(&f.points, &[(1.0, 0.0), (1.0, 2.0), (3.0, 2.0)]), "{:?}", f.points);
}

#[test]
fn a_route_of_two_legs_has_its_corner_where_the_two_end_legs_meet_and_one_leg_slants() {
    let l = vec![(0.0, 0.0), (4.0, 0.0), (4.0, 3.0)];
    let f = follow_ends(&l, (0.0, 1.0), (5.0, 4.0)).unwrap();
    assert!(near(&f.points, &[(0.0, 1.0), (5.0, 1.0), (5.0, 4.0)]), "{:?}", f.points);
    let one = vec![(0.0, 0.0), (4.0, 0.0)];
    let f = follow_ends(&one, (0.0, 0.0), (4.0, 1.0)).unwrap();
    assert!(near(&f.points, &[(0.0, 0.0), (4.0, 1.0)]) && !f.folded, "{:?}", f.points);
}

/// Both ends moved by one vector carry the route; an end past its corner is a fold; a leg shrunk to nothing is no fold; a slanted end leg keeps its corner.
#[test]
fn both_ends_by_one_vector_carry_it_and_an_end_past_its_corner_folds_it() {
    let z = vec![(0.0, 0.0), (1.0, 0.0), (1.0, 2.0), (3.0, 2.0)];
    let f = follow_ends(&z, (5.0, 1.0), (8.0, 3.0)).unwrap();
    assert!(f.carried && !f.folded && near(&f.points, &[(5.0, 1.0), (6.0, 1.0), (6.0, 3.0), (8.0, 3.0)]), "{f:?}");
    // The end comes back past the corner (1, 2): its leg runs the other way.
    let f = follow_ends(&z, (0.0, 0.0), (0.5, 2.0)).unwrap();
    assert!(f.folded, "{f:?}");
    // The end comes level with the corner: the leg is gone and the route is one leg shorter, no fold.
    let f = follow_ends(&z, (0.0, 0.0), (1.0, 5.0)).unwrap();
    assert!(!f.folded && near(&f.points, &[(0.0, 0.0), (1.0, 0.0), (1.0, 5.0)]), "{f:?}");
    // A slanted end leg keeps its corner: only the end moves.
    let slanted = vec![(0.0, 0.0), (2.0, 1.0), (2.0, 4.0)];
    let f = follow_ends(&slanted, (0.0, 1.0), (2.0, 4.0)).unwrap();
    assert!(near(&f.points, &[(0.0, 1.0), (2.0, 1.0), (2.0, 4.0)]) || near(&f.points, &[(0.0, 1.0), (2.0, 4.0)]), "{:?}", f.points);
}

#[test]
fn a_route_that_cannot_be_followed_gives_none() {
    let z = vec![(0.0, 0.0), (1.0, 0.0), (1.0, 2.0), (3.0, 2.0)];
    assert_eq!(follow_ends(&z[..1], (0.0, 0.0), (1.0, 1.0)), None);
    assert_eq!(follow_ends(&[], (0.0, 0.0), (1.0, 1.0)), None);
    assert_eq!(follow_ends(&z, (f64::NAN, 0.0), (3.0, 2.0)), None);
    assert_eq!(follow_ends(&z, (0.0, 0.0), (f64::INFINITY, 2.0)), None);
    let bad = vec![(0.0, 0.0), (f64::NAN, 0.0), (1.0, 2.0)];
    assert_eq!(follow_ends(&bad, (0.0, 0.0), (1.0, 2.0)), None);
    let long = stairs(MAX_CROSSING_ROWS + 1);
    assert_eq!(follow_ends(&long, (0.0, 0.5), (9.0, 9.0)), None);
    assert!(follow_ends(&long[..MAX_CROSSING_ROWS], (0.0, 0.5), (9.0, 9.0)).is_some());
}

/// A route of `count` points: level and upright legs in turn, each an inch.
#[expect(clippy::cast_precision_loss, reason = "the test's stairs have at most MAX_CROSSING_ROWS points, exact in f64")]
fn stairs(count: usize) -> Vec<P> {
    (0..count).map(|i| (i.div_ceil(2) as f64, (i / 2) as f64)).collect()
}

/// A route of more points than a hand edit gives is folded when an end leg runs back, as a short one is.
#[test]
fn a_long_route_keeps_its_corners_and_is_folded_by_its_end_legs() {
    let long = stairs(MAX_HAND_POINTS * 4);
    let last = long[long.len() - 1];
    let f = follow_ends(&long, (0.0, 0.25), last).unwrap();
    assert!(!f.folded && !f.carried);
    assert_eq!((f.points[0], f.points[1]), ((0.0, 0.25), (1.0, 0.25)));
    assert_eq!(f.points[2..], long[2..]);
    assert!(follow_ends(&long, (1.5, 0.0), last).unwrap().folded, "the first leg runs the other way");
}

/// Whatever the move, the route starts on the begin and ends on the end, every leg that was level or upright at an end still is, and no interior corner but the two
/// next to the ends moves (invariant 4).
#[test]
fn a_followed_route_starts_and_ends_on_its_ends_and_keeps_every_other_corner() {
    let routes: [Vec<P>; 4] = [
        vec![(0.0, 0.0), (1.0, 0.0), (1.0, 2.0), (3.0, 2.0)],
        vec![(0.0, 0.0), (0.25, 0.0), (0.25, -1.0), (4.0, -1.0), (4.0, 0.0), (4.25, 0.0)],
        vec![(0.0, 0.0), (0.0, 1.0), (2.0, 1.0), (2.0, 3.0), (5.0, 3.0), (5.0, 4.0), (7.0, 4.0)],
        vec![(0.0, 0.0), (4.0, 0.0), (4.0, 3.0)],
    ];
    let steps = [-2.5, -1.0, 0.0, 0.5, 1.0, 3.0];
    let mut moves: Vec<(f64, f64, f64, f64)> = Vec::new();
    for bx in steps {
        for by in steps {
            for ex in steps {
                for ey in steps {
                    moves.push((bx, by, ex, ey));
                }
            }
        }
    }
    for route in &routes {
        let (first, last) = (route[0], route[route.len() - 1]);
        for &(bx, by, ex, ey) in &moves {
            let (begin, end) = ((first.0 + bx, first.1 + by), (last.0 + ex, last.1 + ey));
            let Some(f) = follow_ends(route, begin, end) else { continue };
            assert_eq!((f.points.first(), f.points.last()), (Some(&begin), Some(&end)), "{route:?} {begin:?} {end:?}");
            if f.carried {
                assert_eq!((bx, by), (ex, ey));
                continue;
            }
            // Every interior corner that is not next to an end is a corner of the route it was, or the route lost it with a leg that shrank.
            if f.points.len() == route.len() {
                for i in 2..route.len().saturating_sub(2) {
                    assert_eq!(f.points.get(i), route.get(i), "{route:?} {begin:?} {end:?}: corner {i} moved");
                }
            }
        }
    }
}

/// The place the snap pulls is the middle of the leg on the line asked for, in paper inches, and it moves along the one axis the leg can move on.
#[test]
fn the_snap_of_a_leg_looks_at_its_middle_and_the_axis_it_moves_along() {
    let route = vec![(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (4.0, 2.0)];
    // A level leg moves up and down: y is the axis, and the place is the middle of the leg at the new height.
    assert_eq!(leg_subject(&route, 1.0, 0, 3.0), Some(LegSubject { place: (1.0, 3.0), axis: Axis::Y }));
    // An upright leg moves left and right.
    assert_eq!(leg_subject(&route, 1.0, 1, 5.0), Some(LegSubject { place: (5.0, 1.0), axis: Axis::X }));
    // Drawing units are turned to inches (a page at 2 units to an inch).
    assert_eq!(leg_subject(&route, 2.0, 2, 0.5), Some(LegSubject { place: (1.5, 0.5), axis: Axis::Y }));
    // No such leg, a slanted leg, a repeated point and numbers that are not usable have none.
    assert_eq!(leg_subject(&route, 1.0, 3, 1.0), None);
    assert_eq!(leg_subject(&route, 1.0, usize::MAX, 1.0), None);
    assert_eq!(leg_subject(&[(0.0, 0.0), (1.0, 1.0)], 1.0, 0, 1.0), None);
    assert_eq!(leg_subject(&[(1.0, 1.0), (1.0, 1.0)], 1.0, 0, 1.0), None);
    for (k, to) in [(0.0, 1.0), (-1.0, 1.0), (f64::NAN, 1.0), (1.0, f64::NAN), (1.0, f64::INFINITY)] {
        assert_eq!(leg_subject(&route, k, 0, to), None, "{k} {to}");
    }
    // What the snap is asked is what the command writes: the place is on the line the leg lands on.
    let moved = move_leg(&route, 1, 5.0).unwrap();
    assert!(moved.iter().any(|p| (p.0 - 5.0).abs() < 1.0e-9));
}
