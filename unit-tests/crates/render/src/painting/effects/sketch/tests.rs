//! The vectors of a sketch for the generator, the cap half, the
//! clamps of the seeds, and the edge cases.

use kurbo::{BezPath, CubicBez, ParamCurve, ParamCurveArclen, ParamCurveDeriv, PathEl, Point, Vec2};

use super::{Cells, Channel, MAX_POINTS, Sketched, Sketcher, TooManyPoints, seed_for, share};

fn cells(amount: u8, line_change: f64, fill_change: f64) -> Cells {
    Cells { amount, line_change, fill_change, line_weight: 0.0, seed: 7 }
}

/// A sketcher for a page with no scale, with the seed.
pub(super) fn sketcher(amount: u8, line_change: f64, fill_change: f64) -> Sketcher {
    Sketcher { cells: cells(amount, line_change, fill_change), seed: 7, paper_per_unit: 1.0 }
}

pub(super) fn draw(sketcher: &Sketcher, path: &BezPath, channel: Channel) -> Sketched {
    sketcher.sketch(path, channel, MAX_POINTS).expect("within the cap")
}

pub(super) fn polyline(points: &[(f64, f64)], closed: bool) -> BezPath {
    let mut path = BezPath::new();
    for (i, &(x, y)) in points.iter().enumerate() {
        if i == 0 {
            path.move_to((x, y));
        } else {
            path.line_to((x, y));
        }
    }
    if closed {
        path.close_path();
    }
    path
}

pub(super) fn line(to: (f64, f64)) -> BezPath {
    polyline(&[(0.0, 0.0), to], false)
}

/// Where each element that draws ends.
pub(super) fn ends(path: &BezPath) -> Vec<Point> {
    path.elements()
        .iter()
        .filter_map(|el| match *el {
            PathEl::LineTo(p) | PathEl::QuadTo(_, p) | PathEl::CurveTo(_, _, p) => Some(p),
            PathEl::MoveTo(_) | PathEl::ClosePath => None,
        })
        .collect()
}

/// The cubics of a path, each with the point it starts at.
pub(super) fn cubics(path: &BezPath) -> Vec<CubicBez> {
    let (mut start, mut last, mut out) = (Point::ZERO, Point::ZERO, Vec::new());
    for el in path.elements() {
        match *el {
            PathEl::MoveTo(p) => {
                start = p;
                last = p;
            }
            PathEl::LineTo(p) => last = p,
            PathEl::QuadTo(_, p) => last = p,
            PathEl::CurveTo(c1, c2, p) => {
                out.push(CubicBez::new(last, c1, c2, p));
                last = p;
            }
            PathEl::ClosePath => last = start,
        }
    }
    out
}

pub(super) fn near(a: Point, b: Point, tolerance: f64) -> bool {
    a.distance(b) <= tolerance
}

#[test]
fn v3_the_shares_of_a_seed() {
    let first_five = |seed: u32, channel: Channel| (1..=5).map(|i| share(seed, channel, 0, i)).collect::<Vec<_>>();
    let close = |got: &[f64], want: [f64; 5]| got.iter().zip(want).all(|(g, w)| (g - w).abs() <= 1.0e-6);
    let stroke = first_five(7, Channel::Stroke);
    assert!(close(&stroke, [-0.794963, 0.305140, 0.978095, 0.777238, 0.945502]), "{stroke:?}");
    let fill = first_five(7, Channel::Fill);
    assert!(close(&fill, [0.904705, 0.479099, 0.538292, -0.433008, -0.750045]), "{fill:?}");
    assert!((share(8, Channel::Stroke, 0, 1) - 0.240177).abs() <= 1.0e-6);
}

#[test]
fn a_change_of_nought_leaves_that_path_as_it_is() {
    let path = polyline(&[(0.0, 0.0), (2.0, 0.0), (2.0, 1.0)], true);
    let sketcher = sketcher(5, 0.14, 0.0);
    let fill = draw(&sketcher, &path, Channel::Fill);
    assert_eq!((fill.path, fill.points), (path.clone(), 0));
    assert_eq!(sketcher.count_points(&path, Channel::Fill, MAX_POINTS), Ok(0));
    assert!(draw(&sketcher, &path, Channel::Stroke).points > 0);
}

#[test]
fn v8_a_polyline_of_three_thousand_short_pieces_is_refused() {
    let pieces: Vec<(f64, f64)> = (0..=3_000).map(|i| (f64::from(i) * 0.1, 0.0)).collect();
    let path = polyline(&pieces, false);
    let sketcher = sketcher(5, 0.2, 0.2);
    assert_eq!(sketcher.sketch(&path, Channel::Stroke, MAX_POINTS), Err(TooManyPoints));
    assert_eq!(sketcher.count_points(&path, Channel::Stroke, MAX_POINTS), Err(TooManyPoints));
}

#[test]
fn the_cap_is_two_thousand_points_and_what_is_left_of_it_counts() {
    let zigzag = |segments: u32| polyline(&(0..=segments).map(|i| (f64::from(i), f64::from(i % 2))).collect::<Vec<_>>(), false);
    let s = sketcher(25, 0.2, 0.2);
    assert_eq!(draw(&s, &zigzag(80), Channel::Stroke).points, MAX_POINTS);
    assert_eq!(s.sketch(&zigzag(81), Channel::Stroke, MAX_POINTS), Err(TooManyPoints));
    assert_eq!(s.count_points(&zigzag(80), Channel::Stroke, MAX_POINTS), Ok(MAX_POINTS));
    // The fill outline gets what the stroke left.
    assert_eq!(s.sketch(&zigzag(2), Channel::Fill, 50).map(|o| o.points), Ok(50));
    assert_eq!(s.sketch(&zigzag(2), Channel::Fill, 49), Err(TooManyPoints));
    assert_eq!(s.count_points(&zigzag(2), Channel::Fill, 49), Err(TooManyPoints));
}

#[test]
fn v10_a_fill_change_that_is_no_number_leaves_the_fill_unmoved_and_the_stroke_sketched() {
    let s = Sketcher { cells: Cells::clamped(5.0, 0.2, f64::NAN, 0.0, 7.0), seed: 7, paper_per_unit: 1.0 };
    let path = line((6.0, 0.0));
    assert_eq!(draw(&s, &path, Channel::Fill).path, path);
    assert_ne!(draw(&s, &path, Channel::Stroke).path, path);
}

#[test]
fn segments_are_numbered_in_path_order_across_subpaths_short_ones_too() {
    let mut path = line((0.01, 0.0));
    path.move_to((0.0, 10.0));
    path.line_to((6.0, 10.0));
    let out = draw(&sketcher(5, 0.3, 0.3), &path, Channel::Stroke);
    assert_eq!(out.points, 5);
    // The long line is segment 1: its first point takes segment 1's share, not segment 0's.
    let moved = ends(&out.path)[1];
    assert!(near(moved, Point::new(1.0, 10.0 + 0.3 * share(7, Channel::Stroke, 1, 1)), 1.0e-9), "{moved:?}");
    assert!((share(7, Channel::Stroke, 1, 1) - 0.728775).abs() <= 1.0e-6);
}

#[test]
fn v12_the_seed_of_a_shape_that_holds_none_takes_its_id() {
    assert_eq!(seed_for(0, 1), 2_433_363_436);
    assert_eq!(seed_for(0, 2), 2_539_140_574);
    assert_eq!(seed_for(7, 1), 440_314_428, "a seed the shape holds is mixed with its ID, as one a style holds is");
    assert_ne!(seed_for(7, 1), seed_for(7, 2), "equal seeds, other IDs, other wobbles");
    let close = |seed: u32, want: [f64; 3]| (1..=3).zip(want).all(|(i, w)| (share(seed, Channel::Stroke, 0, i) - w).abs() <= 1.0e-6);
    assert!(close(seed_for(0, 1), [0.447953, 0.187432, 0.534207]));
    assert!(close(seed_for(0, 2), [0.465819, -0.876210, 0.997838]));
}

/// A quarter of the circle of radius 6 about the origin, counterclockwise from (6, 0), as one cubic.
fn quarter_circle() -> (CubicBez, BezPath) {
    let k = 6.0 * 0.552_284_749_830_793_4;
    let cubic = CubicBez::new((6.0, 0.0), (6.0, k), (k, 6.0), (0.0, 6.0));
    let mut path = BezPath::new();
    path.move_to(cubic.p0);
    path.curve_to(cubic.p1, cubic.p2, cubic.p3);
    (cubic, path)
}

#[test]
fn the_points_of_a_curve_sit_at_even_arc_lengths_and_move_along_its_left_normal() {
    let (cubic, path) = quarter_circle();
    let out = draw(&sketcher(5, 0.3, 0.3), &path, Channel::Stroke);
    assert_eq!(out.points, 5);
    let length = cubic.arclen(1.0e-9);
    let spacing = length / 6.0;
    for (i, moved) in (1_u32..).zip(ends(&out.path).iter().take(5)) {
        let t = cubic.inv_arclen(spacing * f64::from(i), 1.0e-9);
        let tangent = cubic.deriv().eval(t).to_vec2().normalize();
        let left = Vec2::new(-tangent.y, tangent.x);
        let want = cubic.eval(t) + left * (share(7, Channel::Stroke, 0, u64::from(i)) * 0.3 * spacing);
        assert!(near(*moved, want, 1.0e-6), "point {i}: {moved:?}, expected {want:?}");
    }
    // The curve leaves its ends the way the true one does.
    let pieces = cubics(&out.path);
    assert!(near(pieces[0].p1, Point::new(6.0, spacing / 3.0), 1.0e-6), "{:?}", pieces[0].p1);
    assert!(near(pieces[5].p2, Point::new(spacing / 3.0, 6.0), 1.0e-6), "{:?}", pieces[5].p2);
    assert_eq!(pieces[5].p3, Point::new(0.0, 6.0));
}

/// A path of very many short pieces is counted without measuring past the cap: the count stops at the first segment over it.
#[test]
fn a_long_path_is_refused_as_soon_as_the_cap_is_passed() {
    let pieces: Vec<(f64, f64)> = (0..200_000).map(|i| (f64::from(i), 0.0)).collect();
    let s = sketcher(1, 0.2, 0.2);
    assert_eq!(s.count_points(&polyline(&pieces, false), Channel::Stroke, MAX_POINTS), Err(TooManyPoints));
}
