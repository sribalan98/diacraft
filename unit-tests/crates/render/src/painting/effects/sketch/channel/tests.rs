use kurbo::{BezPath, PathEl, Point};

use super::super::tests::{cubics, draw, ends, line, near, polyline, sketcher};
use super::Channel;

fn assert_points(got: &[Point], want: &[(f64, f64)], tolerance: f64) {
    assert_eq!(got.len(), want.len(), "{got:?}");
    for (i, (g, &(x, y))) in got.iter().zip(want).enumerate() {
        assert!(near(*g, Point::new(x, y), tolerance), "point {i}: {g:?}, expected ({x}, {y})");
    }
}

#[test]
fn v4_the_points_of_a_six_inch_segment() {
    let out = draw(&sketcher(5, 0.3, 0.3), &line((6.0, 0.0)), Channel::Stroke);
    assert_eq!(out.points, 5);
    assert_eq!(out.path.elements().first(), Some(&PathEl::MoveTo(Point::ZERO)), "the start does not move");
    let want = [(1.0, -0.238489), (2.0, 0.091542), (3.0, 0.293428), (4.0, 0.233172), (5.0, 0.283651), (6.0, 0.0)];
    assert_points(&ends(&out.path), &want, 1.0e-6);
    assert_eq!(ends(&out.path).last(), Some(&Point::new(6.0, 0.0)), "the end is the true end, not near it");
    let pieces = cubics(&out.path);
    assert_eq!(pieces.len(), 6, "a cubic from each point to the next");
    let (first, last) = (pieces.first().expect("pieces"), pieces.last().expect("pieces"));
    // The end tangents are the true segment's, a third of the spacing in from each end.
    assert!(near(first.p1, Point::new(1.0 / 3.0, 0.0), 1.0e-9), "{:?}", first.p1);
    assert!(near(last.p2, Point::new(6.0 - 1.0 / 3.0, 0.0), 1.0e-9), "{:?}", last.p2);
    // The tangent of an inner point is half the chord of its two neighbours.
    let tangent = (pieces[1].p3 - pieces[0].p0) * 0.5;
    assert!(near(pieces[0].p2, pieces[0].p3 - tangent / 3.0, 1.0e-9), "{pieces:?}");
    assert!(near(pieces[1].p1, pieces[1].p0 + tangent / 3.0, 1.0e-9), "{pieces:?}");
}

#[test]
fn v5_fewer_points_wobble_more_and_none_strays_past_the_spacing() {
    let furthest = |amount: u8| {
        let out = draw(&sketcher(amount, 0.5, 0.5), &line((26.0, 0.0)), Channel::Stroke);
        assert_eq!(out.points, usize::from(amount));
        ends(&out.path).iter().map(|p| p.y.abs()).fold(0.0, f64::max)
    };
    let (one, many) = (furthest(1), furthest(25));
    assert!(one <= 6.5 && many <= 0.5, "{one} {many}");
    assert!(one > 0.5, "1 wobbles most: {one} against {many}");
}

#[test]
fn v2_a_ten_percent_change_moves_no_point_past_ten_percent_of_the_segment_and_an_amount_of_nought_leaves_it_unbroken() {
    let path = line((100.0 / 72.0, 0.0));
    for amount in 1..=25 {
        let out = draw(&sketcher(amount, 0.1, 0.1), &path, Channel::Stroke);
        assert_eq!(out.points, usize::from(amount), "amount {amount}");
        assert!(ends(&out.path).iter().all(|p| p.y.abs() <= 10.0 / 72.0), "amount {amount}: {:?}", ends(&out.path));
    }
    let none = draw(&sketcher(0, 0.1, 0.1), &path, Channel::Stroke);
    assert_eq!((none.path, none.points), (path, 0));
}

#[test]
fn v8_the_short_sides_of_a_rectangle_under_five_hundredths_wide_stay_straight() {
    let path = polyline(&[(0.0, 0.0), (0.04, 0.0), (0.04, 1.0), (0.0, 1.0)], true);
    let out = draw(&sketcher(5, 0.3, 0.3), &path, Channel::Stroke);
    assert_eq!(out.points, 10, "the two long sides only");
    let straight: Vec<_> = out.path.elements().iter().filter(|el| matches!(el, PathEl::LineTo(_))).collect();
    // The bottom and the top are the 0.04 in sides; the left one is the closing line, which is sketched.
    assert_eq!(straight, [&PathEl::LineTo(Point::new(0.04, 0.0)), &PathEl::LineTo(Point::new(0.0, 1.0))]);
}

#[test]
fn the_shortest_segment_is_judged_on_paper() {
    let path = line((1.0, 0.0));
    let mut s = sketcher(5, 0.2, 0.2);
    for (paper_per_unit, points) in [(1.0, 5), (0.05, 5), (0.049, 0), (10.0, 5)] {
        s.paper_per_unit = paper_per_unit;
        assert_eq!(draw(&s, &path, Channel::Stroke).points, points, "{paper_per_unit}");
    }
    // The scale only says which segments are short: the curve in the shape's frame is the same.
    s.paper_per_unit = 1.0;
    let one = draw(&s, &path, Channel::Stroke);
    s.paper_per_unit = 400.0;
    assert_eq!(draw(&s, &path, Channel::Stroke), one);
}

#[test]
fn e3_the_ends_of_every_segment_stay_on_their_true_points() {
    let corners = [(0.0, 0.0), (3.0, 0.0), (3.0, 2.0), (5.0, 2.0)];
    let out = draw(&sketcher(5, 0.5, 0.5), &polyline(&corners, false), Channel::Stroke);
    let got = ends(&out.path);
    assert_eq!(got.len(), 18);
    // Every sixth point is the end of a segment, exactly.
    for (i, &(x, y)) in corners.iter().enumerate().skip(1) {
        assert_eq!(got[i * 6 - 1], Point::new(x, y));
    }
    assert!(!out.path.elements().iter().any(|el| matches!(el, PathEl::ClosePath)), "an open path stays open");
}

#[test]
fn e3_each_corner_keeps_its_angle() {
    let out = draw(&sketcher(5, 0.5, 0.5), &polyline(&[(0.0, 0.0), (3.0, 0.0), (3.0, 2.0)], false), Channel::Stroke);
    let pieces = cubics(&out.path);
    let into = pieces[5].p3 - pieces[5].p2;
    let out_of = pieces[6].p1 - pieces[6].p0;
    assert!(into.x > 0.0 && into.y.abs() < 1.0e-9, "{into:?}");
    assert!(out_of.y > 0.0 && out_of.x.abs() < 1.0e-9, "{out_of:?}");
}

#[test]
fn a_closing_line_is_a_segment_and_the_subpath_stays_closed() {
    let square = polyline(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)], true);
    let out = draw(&sketcher(5, 0.2, 0.2), &square, Channel::Stroke);
    assert_eq!(out.points, 20);
    assert_eq!(out.path.elements().last(), Some(&PathEl::ClosePath));
    assert_eq!(ends(&out.path).last(), Some(&Point::ZERO), "the closing line's points end on the start");
    // A path that already came back to its start has no closing line to sketch.
    let back = polyline(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (0.0, 0.0)], true);
    let same = draw(&sketcher(5, 0.2, 0.2), &back, Channel::Stroke);
    assert_eq!(same.points, 20);
    assert_eq!(same.path, out.path, "the same four segments");
}

#[test]
fn e4_a_segment_of_no_length_or_no_number_is_drawn_as_it_is() {
    let s = sketcher(5, 0.2, 0.2);
    let mut zero = BezPath::new();
    zero.move_to((1.0, 1.0));
    zero.line_to((1.0, 1.0));
    zero.curve_to((1.0, 1.0), (1.0, 1.0), (1.0, 1.0));
    zero.quad_to((1.0, 1.0), (1.0, 1.0));
    let out = draw(&s, &zero, Channel::Stroke);
    assert_eq!((out.path, out.points), (zero, 0));
    // A curve whose length overflows has no finite length either.
    for bad in [f64::NAN, f64::INFINITY, 1.0e308] {
        let mut path = BezPath::new();
        path.move_to((0.0, 0.0));
        path.curve_to((bad, 0.0), (-bad, 1.0), (1.0, 1.0));
        let out = draw(&s, &path, Channel::Stroke);
        assert_eq!(out.points, 0, "{bad}");
        assert_eq!(out.path.elements().len(), path.elements().len(), "{bad}");
        assert!(matches!(out.path.elements()[1], PathEl::CurveTo(..)), "{bad}");
    }
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(draw(&s, &line((bad, 1.0)), Channel::Stroke).points, 0, "{bad}");
    }
    let mut scale = s;
    for bad in [f64::NAN, 0.0, -1.0] {
        scale.paper_per_unit = bad;
        assert_eq!(draw(&scale, &line((6.0, 0.0)), Channel::Stroke).points, 0, "{bad}");
    }
}

#[test]
fn an_end_whose_control_point_sits_on_it_takes_the_direction_of_the_next() {
    let mut path = BezPath::new();
    path.move_to((0.0, 0.0));
    path.curve_to((0.0, 0.0), (3.0, 3.0), (3.0, 3.0));
    let out = draw(&sketcher(5, 0.2, 0.2), &path, Channel::Stroke);
    let pieces = cubics(&out.path);
    assert_eq!(pieces.len(), 6);
    let (start, end) = (pieces[0].p1 - pieces[0].p0, pieces[5].p3 - pieces[5].p2);
    assert!(start.x > 0.0 && (start.x - start.y).abs() < 1.0e-9, "{start:?}");
    assert!(end.x > 0.0 && (end.x - end.y).abs() < 1.0e-9, "{end:?}");
}

#[test]
fn a_quadratic_segment_is_sketched_too() {
    let mut path = BezPath::new();
    path.move_to((0.0, 0.0));
    path.quad_to((3.0, 3.0), (6.0, 0.0));
    let out = draw(&sketcher(5, 0.2, 0.2), &path, Channel::Stroke);
    assert_eq!(out.points, 5);
    assert_eq!(ends(&out.path).last(), Some(&Point::new(6.0, 0.0)));
}

#[test]
fn a_wobble_is_the_same_every_time_and_differs_by_seed_and_channel() {
    let path = polyline(&[(0.0, 0.0), (2.0, 0.0), (2.0, 1.0), (0.0, 1.0)], true);
    let s = sketcher(5, 0.2, 0.2);
    assert_eq!(draw(&s, &path, Channel::Stroke), draw(&s, &path, Channel::Stroke));
    assert_ne!(draw(&s, &path, Channel::Stroke).path, draw(&s, &path, Channel::Fill).path);
    let mut other = s;
    other.seed = 8;
    assert_ne!(draw(&s, &path, Channel::Stroke).path, draw(&other, &path, Channel::Stroke).path);
}

#[test]
fn huge_and_tiny_paths_end_within_the_cap_with_finite_points() {
    let s = sketcher(25, 1.0, 1.0);
    for size in [1.0e-300, 1.0e-3, 1.0, 1.0e9, 1.0e15] {
        let mut path = BezPath::new();
        path.move_to((size, size));
        path.curve_to((2.0 * size, size), (size, 2.0 * size), (size, size));
        path.curve_to((-size, size), (size, -size), (2.0 * size, 2.0 * size));
        path.close_path();
        let out = draw(&s, &path, Channel::Stroke);
        // Three segments of 25 points, but for the sizes too small to see.
        assert_eq!(out.points, if size < 0.05 { 0 } else { 75 }, "{size}");
        assert!(out.path.elements().len() <= path.elements().len() + out.points + 3, "{size}");
        assert!(out.path.elements().iter().all(|el| match *el {
            PathEl::CurveTo(a, b, c) => [a, b, c].iter().all(|p| p.is_finite()),
            PathEl::MoveTo(p) | PathEl::LineTo(p) => p.is_finite(),
            PathEl::QuadTo(a, b) => a.is_finite() && b.is_finite(),
            PathEl::ClosePath => true,
        }));
    }
}
