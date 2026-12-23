use super::*;

const SQUARE: [P; 4] = [(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)];

#[test]
fn a_point_is_inside_a_polygon_by_the_even_odd_rule() {
    assert!(inside_polygon(&SQUARE, (1.0, 1.0)));
    assert!(!inside_polygon(&SQUARE, (3.0, 1.0)));
    // A diamond: the corner of its box is outside it.
    let diamond = [(1.0, 0.0), (2.0, 1.0), (1.0, 2.0), (0.0, 1.0)];
    assert!(inside_polygon(&diamond, (1.0, 1.0)));
    assert!(!inside_polygon(&diamond, (0.1, 0.1)));
    assert!(!inside_polygon(&SQUARE[..2], (1.0, 0.0)), "two points enclose nothing");
    assert!(!inside_polygon(&SQUARE, (f64::NAN, 1.0)));
}

#[test]
fn distance_to_a_polyline_is_to_its_nearest_segment() {
    let line = [(0.0, 0.0), (4.0, 0.0), (4.0, 3.0)];
    assert!(near_polyline(&line, false, (2.0, 0.05), 0.1));
    assert!(near_polyline(&line, false, (4.05, 2.0), 0.1));
    assert!(!near_polyline(&line, false, (2.0, 1.0), 0.1));
    assert!(!near_polyline(&line, false, (0.0, 3.0), 0.1), "open: the last point is not joined to the first");
    assert!(near_polyline(&line, true, (2.0, 1.5), 1.6), "closed: it is");
    assert!(!near_polyline(&line, false, (f64::INFINITY, 0.0), 1.0e9));
    assert!(near_polyline(&[(1.0, 1.0)], false, (1.0, 1.05), 0.1));
}

#[test]
fn snapping_rounds_to_the_nearest_line_of_the_grid() {
    assert_eq!(snap(1.2, 0.5, 0.0), 1.0);
    assert_eq!(snap(1.3, 0.5, 0.0), 1.5);
    assert_eq!(snap(1.3, 0.5, 0.1), 1.1);
    assert_eq!(snap(1.3, 0.0, 0.0), 1.3, "no pitch: no snap");
    assert!(snap(f64::NAN, 0.5, 0.0).is_nan());
}

#[test]
fn bounds_skip_hostile_points() {
    assert_eq!(bounds_of(&[(1.0, 2.0), (f64::NAN, 0.0), (3.0, -1.0)]), Some(((1.0, -1.0), (3.0, 2.0))));
    assert_eq!(bounds_of(&[]), None);
    assert_eq!(ordered((3.0, 1.0), (1.0, 4.0)), ((1.0, 1.0), (3.0, 4.0)));
    assert!(crate::test_support::edit::box_inside(((1.0, 1.0), (2.0, 2.0)), ((0.0, 0.0), (3.0, 3.0))));
    assert!(!crate::test_support::edit::box_inside(((1.0, 1.0), (4.0, 2.0)), ((0.0, 0.0), (3.0, 3.0))));
}

#[test]
fn an_arc_through_three_points_stays_on_its_circle_and_ends_where_it_should() {
    // A half circle of radius 1 about (1, 0), from the left to the right through the top.
    let points = elliptical_arc((0.0, 0.0), (1.0, 1.0), (2.0, 0.0), 1.0);
    assert_eq!(points.last().copied(), Some((2.0, 0.0)));
    assert!(points.iter().all(|p| (distance(*p, (1.0, 0.0)) - 1.0).abs() < 1e-9), "{points:?}");
    assert!(points.iter().all(|p| p.1 >= -1e-9), "it goes over the top, the way the middle point says: {points:?}");
    // The same through the bottom.
    let under = elliptical_arc((0.0, 0.0), (1.0, -1.0), (2.0, 0.0), 1.0);
    assert!(under.iter().all(|p| p.1 <= 1e-9), "{under:?}");
    // An ellipse twice as wide as tall (x over y is 2): a half-ellipse from (0, 0) to (4, 0) through (2, 1).
    let wide = elliptical_arc((0.0, 0.0), (2.0, 1.0), (4.0, 0.0), 2.0);
    assert!(
        wide.iter().all(|p| ((p.0 - 2.0) / 2.0).powi(2) + p.1.powi(2) - 1.0 < 1e-9 && (((p.0 - 2.0) / 2.0).powi(2) + p.1.powi(2) - 1.0).abs() < 1e-9),
        "{wide:?}"
    );
    // Three points on a line, and hostile numbers: the straight piece.
    assert_eq!(elliptical_arc((0.0, 0.0), (1.0, 0.0), (2.0, 0.0), 1.0), vec![(2.0, 0.0)]);
    assert_eq!(elliptical_arc((0.0, 0.0), (f64::NAN, 1.0), (2.0, 0.0), 1.0), vec![(2.0, 0.0)]);
    assert_eq!(elliptical_arc((0.0, 0.0), (1.0, 1.0), (2.0, 0.0), f64::NAN).len(), 16, "a ratio that is not a number is a circle");
}

#[test]
fn a_polygon_is_cut_into_triangles_that_cover_its_area_once() {
    let area = |poly: &[P], tris: &[[usize; 3]]| -> f64 {
        tris.iter()
            .map(|t| {
                let (a, b, c) = (poly[t[0]], poly[t[1]], poly[t[2]]);
                ((b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0)).abs() / 2.0
            })
            .sum()
    };
    assert_eq!(triangulate(&SQUARE).len(), 2);
    assert!((area(&SQUARE, &triangulate(&SQUARE)) - 4.0).abs() < 1e-9);
    // Clockwise, and with the closing vertex repeated: the same.
    let clockwise: Vec<P> = SQUARE.iter().rev().copied().chain(std::iter::once(SQUARE[3])).collect();
    assert!((area(&clockwise, &triangulate(&clockwise)) - 4.0).abs() < 1e-9);
    // An arrowhead (concave): 3 by 2 with a notch of 1.5 square inches, area 4.5.
    let notched = [(0.0, 0.0), (3.0, 0.0), (3.0, 2.0), (1.5, 1.0), (0.0, 2.0)];
    let tris = triangulate(&notched);
    assert_eq!(tris.len(), 3);
    assert!((area(&notched, &tris) - 4.5).abs() < 1e-9, "the notch is not filled: {tris:?}");
    // Nothing to fill, and hostile points.
    assert!(triangulate(&SQUARE[..2]).is_empty());
    assert!(triangulate(&[(0.0, 0.0), (1.0, f64::NAN), (2.0, 0.0)]).is_empty());
    // A line folded on itself has no area and still ends.
    let _ = triangulate(&[(0.0, 0.0), (1.0, 0.0), (2.0, 0.0), (1.0, 0.0)]);
}

/// The area a ring encloses, by the shoelace over its corners: its last corner repeats its first, and a hole walked the other way takes from it.
fn ring_area(ring: &[P]) -> f64 {
    ring.windows(2).map(|w| w[0].0 * w[1].1 - w[1].0 * w[0].1).sum::<f64>().abs() / 2.0
}

/// The area the triangles cover, each counted whole: more than the ring's when they spill out of it or lie on one another, less when they leave a gap.
fn covered(ring: &[P], triangles: &[[usize; 3]]) -> f64 {
    triangles
        .iter()
        .map(|t| {
            let (a, b, c) = (ring[t[0]], ring[t[1]], ring[t[2]]);
            ((b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0)).abs() / 2.0
        })
        .sum()
}

#[test]
fn a_ring_with_holes_joined_by_bridges_or_touching_itself_is_filled_once_and_no_further() {
    // A 10 by 10 square with a 4 by 4 hole, joined to the outline by a bridge from its lower left corner and back (a hole shares its outline's member).
    let one_hole =
        [(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0), (0.0, 0.0), (3.0, 3.0), (3.0, 7.0), (7.0, 7.0), (7.0, 3.0), (3.0, 3.0), (0.0, 0.0)];
    // Two holes whose bridges start at the same corner.
    let two_holes = [
        (0.0, 0.0),
        (10.0, 0.0),
        (10.0, 10.0),
        (0.0, 10.0),
        (0.0, 0.0),
        (2.0, 6.0),
        (2.0, 8.0),
        (4.0, 8.0),
        (4.0, 6.0),
        (2.0, 6.0),
        (0.0, 0.0),
        (6.0, 2.0),
        (6.0, 4.0),
        (8.0, 4.0),
        (8.0, 2.0),
        (6.0, 2.0),
        (0.0, 0.0),
    ];
    // Two triangles that meet at one point, which the ring passes twice.
    let touching = [(0.0, 0.0), (4.0, 0.0), (2.0, 2.0), (4.0, 4.0), (0.0, 4.0), (2.0, 2.0), (0.0, 0.0)];
    for (name, ring, area) in [("one hole", &one_hole[..], 84.0), ("two holes", &two_holes[..], 92.0), ("touching", &touching[..], 8.0)] {
        assert!((ring_area(ring) - area).abs() < 1e-9, "{name}: the ring itself");
        let triangles = triangulate(ring);
        assert_eq!(triangles.len(), ring.len() - 3, "{name}: a triangle for every corner but two");
        let covers = covered(ring, &triangles);
        assert!((covers - area).abs() < 1e-9, "{name}: the triangles cover {covers} of a ring of {area}");
    }
}

#[test]
fn a_ring_that_crosses_itself_still_ends_in_a_fan_within_its_work() {
    let crossing = [(0.0, 0.0), (2.0, 2.0), (2.0, 0.0), (0.0, 2.0), (0.0, 0.0)];
    let mut work = 1_000;
    assert_eq!(triangulate_within(&crossing, &mut work).len(), 2);
    assert!(work > 0 && work < 1_000, "it took some of the work and ended: {work} left");
    let mut none = 0;
    assert_eq!(triangulate_within(&crossing, &mut none).len(), 2, "with no work left it is cut as a fan at once");
}

/// A spiral band, a simple polygon whose ears are searched for at length, with its first corner repeated at the end.
fn spiral(corners: usize) -> Vec<P> {
    let half = corners / 2;
    let side = |wide: f64| {
        (0..half).map(move |i| {
            let turn = i as f64 / half as f64 * 12.0 * std::f64::consts::PI;
            let radius = 1.0 + wide + i as f64 / half as f64 * 12.0 * std::f64::consts::PI;
            (radius * turn.cos(), radius * turn.sin())
        })
    };
    let mut ring: Vec<P> = side(0.0).chain(side(3.0).rev()).collect();
    ring.push(ring[0]);
    ring
}

#[test]
fn cutting_ears_stops_at_the_work_it_is_given_and_fans_what_is_left() {
    let ring = spiral(4_000);
    let mut work = 50_000;
    let triangles = triangulate_within(&ring, &mut work);
    assert_eq!(work, 0, "the work ran out");
    assert_eq!(triangles.len(), ring.len() - 1 - 2, "every corner but two has its triangle, ear or fan");
    assert!(triangles.iter().flatten().all(|&n| n < ring.len()));
    // With work to spare the answer is the plain one, and what was not needed is left.
    let mut plenty = 1_000;
    assert_eq!(triangulate_within(&SQUARE, &mut plenty), triangulate(&SQUARE));
    assert!(plenty > 0 && plenty < 1_000);
}

#[test]
fn a_line_takes_a_point_a_gap_away_and_only_while_it_has_room() {
    let mut line = Vec::new();
    push_point(&mut line, (0.0, 0.0), 1.0, 3);
    push_point(&mut line, (0.5, 0.0), 1.0, 3);
    push_point(&mut line, (1.0, 0.0), 1.0, 3);
    push_point(&mut line, (1.0, 0.0), 0.0, 3);
    push_point(&mut line, (9.0, 0.0), 1.0, 3);
    assert_eq!(line, [(0.0, 0.0), (1.0, 0.0), (1.0, 0.0)]);
}
