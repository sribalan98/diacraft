use std::f64::consts::{PI, TAU};

use kurbo::{BezPath, Circle, Point, Shape as _};

use super::*;
use crate::draw::shapeops::runs::{Run, Seg, runs_of};

fn p(x: f64, y: f64) -> Point {
    Point::new(x, y)
}

fn line(a: (f64, f64), b: (f64, f64)) -> Run {
    Run { start: p(a.0, a.1), segs: vec![Seg::Line(p(b.0, b.1))] }
}

fn polygon(points: &[(f64, f64)]) -> Run {
    let mut segs: Vec<Seg> = points.iter().skip(1).map(|q| Seg::Line(p(q.0, q.1))).collect();
    segs.push(Seg::Line(p(points[0].0, points[0].1)));
    Run { start: p(points[0].0, points[0].1), segs }
}

fn circle(x: f64, y: f64, r: f64) -> Run {
    runs_of(&Circle::new((x, y), r).to_path(1.0e-9)).remove(0)
}

fn tracks(runs: &[Run]) -> Vec<Track> {
    runs.iter().map(Track::of).collect()
}

fn touches(runs: &[Run]) -> Vec<Touch> {
    find(&tracks(runs)).unwrap()
}

/// The pieces of the paths, each with its length and whether a touch cuts it.
fn pieces(runs: &[Run]) -> Vec<(f64, bool)> {
    let tracks = tracks(runs);
    let touches = find(&tracks).unwrap();
    let cut = cut(runs, &tracks, &touches).unwrap().expect("every piece lies on a path");
    cut.iter().map(|(run, touched)| (run.path().perimeter(1.0e-9), *touched)).collect()
}

fn assert_lengths(got: &[(f64, bool)], want: &[f64]) {
    assert_eq!(got.len(), want.len(), "{got:?}");
    assert!(got.iter().zip(want).all(|((a, _), b)| (a - b).abs() < 1.0e-4), "{got:?} and not {want:?}");
}

#[test]
fn a_place_of_a_closed_path_is_counted_round_and_a_stretch_goes_on_over_the_start() {
    let square = Track::of(&polygon(&[(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)]));
    assert_eq!((square.count(), square.closed()), (4.0, true));
    assert_eq!((square.at(0.5), square.at(4.5), square.at(-3.5)), (p(1.0, 0.0), p(1.0, 0.0), p(1.0, 0.0)));
    assert_eq!(square.within(0.25, 3.5, 4.5), Some(4.25));
    assert_eq!(square.within(1.0, 3.5, 4.5), None);
    let over = square.stretch(3.5, 4.5);
    assert_eq!(over, Run { start: p(0.0, 1.0), segs: vec![Seg::Line(p(0.0, 0.0)), Seg::Line(p(1.0, 0.0))] });
    assert_eq!(square.near(3.5, p(1.5, -0.25)), (4.75, 0.25), "round the corner that is the start");
    assert!(square.short(3.5, 4.5, 2.1) && !square.short(3.5, 4.5, 1.9));
}

#[test]
fn a_line_touches_a_circle_in_one_place_whose_zone_ends_where_the_two_are_the_tolerance_apart() {
    for r in [0.1, 1.0, 10.0] {
        for order in [false, true] {
            let mut runs = [circle(0.0, 0.0, r), line((-2.0 * r, r), (2.0 * r, r))];
            if order {
                runs.reverse();
            }
            let found = touches(&runs);
            assert_eq!(found.len(), 1, "radius {r}: {found:?}");
            let (tracks, touch) = (tracks(&runs), found[0]);
            for zone in [touch.first, touch.second] {
                let track = &tracks[zone.run];
                assert!(track.at(zone.at).distance(p(0.0, r)) < 1.0e-6 * r, "radius {r}: {:?}", track.at(zone.at));
                for end in [zone.from, zone.to] {
                    let aside = track.at(end).distance(p(0.0, r));
                    assert!((aside / (2.0 * MERGE * r).sqrt() - 1.0).abs() < 1.0e-2, "radius {r}: the zone goes {aside} to a side");
                }
            }
        }
    }
}

#[test]
fn paths_that_cross_run_along_each_other_or_stay_apart_do_not_touch() {
    let ring = circle(0.0, 0.0, 1.0);
    let cases: [(&str, Vec<Run>); 7] = [
        ("a line through the middle", vec![ring.clone(), line((-2.0, 0.1), (2.0, 0.1))]),
        ("the same circle twice", vec![ring.clone(), ring.clone()]),
        ("the circle and itself the other way round", vec![ring.clone(), ring.reversed()]),
        ("a line past the circle", vec![ring.clone(), line((-2.0, 1.000_02), (2.0, 1.000_02))]),
        ("a short line that lies along the circle", vec![ring.clone(), line((-0.002, 1.0), (0.002, 1.0))]),
        (
            "two squares side by side",
            vec![polygon(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]), polygon(&[(1.0, 0.0), (2.0, 0.0), (2.0, 1.0), (1.0, 1.0)])],
        ),
        ("one circle", vec![ring]),
    ];
    for (what, runs) in cases {
        assert_eq!(touches(&runs), [], "{what}");
    }
}

#[test]
fn a_line_along_the_straight_side_of_a_rounded_shape_is_a_stretch_the_two_share_and_no_touch() {
    let rounded = runs_of(&kurbo::RoundedRect::new(0.0, 0.0, 4.0, 2.0, 0.5).to_path(1.0e-9)).remove(0);
    assert_eq!(touches(&[rounded.clone(), line((-1.0, 2.0), (5.0, 2.0))]), []);
    assert_eq!(touches(&[line((1.0, 2.0), (5.0, 2.0)), rounded]), []);
}

#[test]
fn an_arc_that_goes_on_where_a_line_ends_is_cut_by_nothing() {
    let arc = Run { start: p(0.0, 0.0), segs: vec![Seg::Cubic(p(0.55, 0.0), p(1.0, 0.45), p(1.0, 1.0))] };
    let runs = [line((-2.0, 0.0), (0.0, 0.0)), arc];
    let length = runs[1].path().perimeter(1.0e-9);
    assert_lengths(&pieces(&runs), &[2.0, length]);
}

#[test]
fn a_path_that_comes_back_and_touches_itself_is_cut_twice_there() {
    // A line, a wide loop back, and an arch that touches the line from above in its middle, at (2, 0).
    let run = Run {
        start: p(0.0, 0.0),
        segs: vec![Seg::Line(p(4.0, 0.0)), Seg::Line(p(6.0, 3.0)), Seg::Line(p(4.0, 3.0)), Seg::Cubic(p(3.0, -1.0), p(1.0, -1.0), p(0.0, 3.0))],
    };
    let found = touches(std::slice::from_ref(&run));
    assert_eq!(found.len(), 1, "{found:?}");
    assert!((found[0].first.at - 0.5).abs() < 1.0e-6 && (found[0].second.at - 3.5).abs() < 1.0e-6, "{found:?}");
    let whole = run.path().perimeter(1.0e-9);
    let got = pieces(&[run]);
    assert_eq!(got.len(), 3, "{got:?}");
    assert!((got[0].0 - 2.0).abs() < 1.0e-4 && (got.iter().map(|one| one.0).sum::<f64>() - whole).abs() < 1.0e-4, "{got:?}");
}

#[test]
fn the_pieces_of_paths_that_touch_are_all_that_was_drawn_whatever_the_place() {
    for step in 0..60 {
        let angle = f64::from(step) * 0.105;
        let (sin, cos) = angle.sin_cos();
        let (x, y) = (3.0 + cos, 3.0 + sin);
        let tangent = line((x + 2.0 * sin, y - 2.0 * cos), (x - sin, y + cos));
        assert_lengths(&pieces(&[circle(3.0, 3.0, 1.0), tangent.clone()]), &[TAU, 2.0, 1.0]);
        assert_lengths(&pieces(&[tangent, circle(3.0, 3.0, 1.0)]), &[2.0, 1.0, TAU]);
    }
}

#[test]
fn copies_of_a_line_that_touches_are_kept_once_with_the_cuts_of_the_first() {
    let level = line((-2.0, 1.0), (2.0, 1.0));
    let ring = circle(0.0, 0.0, 1.0);
    assert_lengths(&pieces(&[level.clone(), ring.clone(), level.clone()]), &[2.0, 2.0, TAU]);
    assert_lengths(&pieces(&[ring.clone(), level.clone(), level.clone()]), &[TAU, 2.0, 2.0]);
    // A copy that runs the other way.
    assert_lengths(&pieces(&[level.clone(), ring, level.reversed()]), &[2.0, 2.0, TAU]);
}

#[test]
fn the_side_two_squares_share_is_kept_once_with_the_cut_of_a_circle_between_them_in_the_order() {
    let square = polygon(&[(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)]);
    let beside = polygon(&[(2.0, 0.0), (4.0, 0.0), (4.0, 2.0), (2.0, 2.0)]);
    let got = pieces(&[square, circle(1.0, 1.0, 1.0), beside]);
    let quarter = PI / 2.0;
    // The first square from its first cut, at (1, 0): the halves of its lower, right and upper sides up to the corner at the upper left, and the two corners at the left.
    assert_lengths(&got, &[1.0, 1.0, 1.0, 1.0, 2.0, 2.0, quarter, quarter, quarter, quarter, 6.0]);
}

#[test]
fn a_line_inside_a_longer_one_that_is_cut_by_a_touch_stays_as_it_does_without_the_touch() {
    let (long, within, ring) = (line((-3.0, 1.0), (3.0, 1.0)), line((-1.0, 1.0), (2.0, 1.0)), circle(0.0, 0.0, 1.0));
    assert_eq!(crate::draw::shapeops::ops::trim_pieces(&[long.clone(), within.clone()]).unwrap().len(), 2);
    assert_lengths(&pieces(&[long, ring, within]), &[3.0, 3.0, TAU, 1.0, 2.0]);
}

#[test]
fn a_line_between_circles_that_touch_it_close_together_keeps_the_stretch_between_the_two_places() {
    // The zones of the two touches, 0.0045 to each side, meet, and the stretch from one touch to the other is on neither circle.
    let runs = [circle(0.0, 1.0, 1.0), circle(0.008, -1.0, 1.0), line((-2.0, 0.0), (2.0, 0.0))];
    assert_lengths(&pieces(&runs), &[TAU, TAU, 2.0, 0.008, 1.992]);
}

#[test]
fn a_path_nothing_cuts_is_as_it_was_beside_paths_that_touch() {
    let far = circle(20.0, 20.0, 1.0);
    let runs = [far, circle(0.0, 0.0, 1.0), line((-2.0, 1.0), (2.0, 1.0))];
    let got = pieces(&runs);
    assert_lengths(&got, &[TAU, TAU, 2.0, 2.0]);
    assert_eq!(got.iter().map(|one| one.1).collect::<Vec<_>>(), [false, true, true, true]);
}

#[test]
fn a_circle_among_thousands_of_long_slanted_lines_is_looked_at_and_the_lines_are_not_looked_at_together() {
    // 8,000 lines side by side, each across the whole drawing, and one that touches the circle: the pairs of lines alone are 32 million.
    let mut runs: Vec<Run> = (0..8_000).map(|i| line((f64::from(i) * 0.01, 0.0), (f64::from(i) * 0.01 + 80.0, 80.0))).collect();
    runs.push(circle(-20.0, 40.0, 1.0));
    runs.push(line((-25.0, 41.0), (-15.0, 41.0)));
    let mut steps = 2_000_000;
    let found = search(&tracks(&runs), &mut steps).unwrap();
    assert_eq!(found.iter().map(|t| (t.first.run, t.second.run)).collect::<Vec<_>>(), [(8_000, 8_001)]);
}

#[test]
fn a_path_too_far_out_to_tell_a_touch_touches_nothing() {
    for far in [1.0e12, 1.0e300, f64::NAN] {
        assert_eq!(touches(&[circle(0.0, 0.0, 1.0), line((-2.0, 1.0), (far, 1.0))]), []);
    }
}

#[test]
fn a_search_past_its_steps_is_refused() {
    let runs = [circle(0.0, 0.0, 1.0), line((-2.0, 1.0), (2.0, 1.0))];
    assert!(search(&tracks(&runs), &mut 100).is_err());
    let error = too_many();
    assert!(!error.bad_params && error.message.contains("more than 60000000 steps"), "{error:?}");
}

fn face(rings: &[Run]) -> BezPath {
    let mut path = BezPath::new();
    for ring in rings {
        path.extend(ring.path());
        path.close_path();
    }
    path
}

fn areas(faces: &[BezPath]) -> Vec<f64> {
    let mut areas: Vec<f64> = faces.iter().map(kurbo::Shape::area).collect();
    areas.sort_by(f64::total_cmp);
    areas
}

/// Half of the unit circle from the top over the left side to the bottom.
fn left_half() -> Vec<Seg> {
    let k = 0.552_284_749_830_793_4;
    vec![Seg::Cubic(p(-k, 1.0), p(-1.0, k), p(-1.0, 0.0)), Seg::Cubic(p(-1.0, -k), p(-k, -1.0), p(0.0, -1.0))]
}

/// The upper half of the unit circle from the right over the top to the left.
fn right_to_left() -> Vec<Seg> {
    let k = 0.552_284_749_830_793_4;
    vec![Seg::Cubic(p(1.0, k), p(k, 1.0), p(0.0, 1.0)), Seg::Cubic(p(-k, 1.0), p(-1.0, k), p(-1.0, 0.0))]
}

#[test]
fn an_outline_that_narrows_to_nothing_in_the_middle_is_two_faces_and_turned_round_it_is_too() {
    // The two left corners a circle leaves in its square: down the left side, along the bottom, up the circle and back along the top.
    let mut segs = vec![Seg::Line(p(-1.0, -1.0)), Seg::Line(p(0.0, -1.0))];
    let up = Run { start: p(0.0, 1.0), segs: left_half() }.reversed();
    segs.extend(up.segs);
    segs.push(Seg::Line(p(-1.0, 1.0)));
    let ring = Run { start: p(-1.0, 1.0), segs };
    for outline in [face(std::slice::from_ref(&ring)), face(&[ring.reversed()])] {
        let faces = parted(vec![outline]).unwrap();
        let corner = (4.0 - PI) / 4.0;
        assert_eq!(faces.len(), 2);
        assert!(areas(&faces).iter().all(|area| (area - corner).abs() < 1.0e-3), "{:?}", areas(&faces));
    }
}

#[test]
fn an_outline_is_two_faces_where_a_curve_lies_a_hair_short_of_a_line_on_it_or_a_hair_past_it_wherever_it_starts() {
    // The two upper corners a circle leaves in its square: over the circle from the left to the right, up the right side, back along the top and down the left side.
    for past in [0.0, 1.0e-9, -1.0e-9, 4.0e-6, -4.0e-6] {
        let top = 1.0 - past;
        let over = Run { start: p(1.0, 0.0), segs: right_to_left() }.reversed().segs;
        let sides = vec![Seg::Line(p(1.0, top)), Seg::Line(p(-1.0, top)), Seg::Line(p(-1.0, 0.0))];
        let curve_first = Run { start: p(-1.0, 0.0), segs: [over.clone(), sides.clone()].concat() };
        let line_first = Run { start: p(1.0, 0.0), segs: [sides, over].concat() };
        for ring in [&curve_first, &line_first] {
            for outline in [face(std::slice::from_ref(ring)), face(&[ring.reversed()])] {
                let faces = parted(vec![outline]).unwrap();
                let corner = (4.0 - PI) / 4.0;
                assert_eq!(faces.len(), 2, "the curve {past} past the line, from {:?}", ring.start);
                assert!(areas(&faces).iter().all(|area| (area - corner).abs() < 1.0e-3), "{:?}", areas(&faces));
            }
        }
    }
}

#[test]
fn a_ring_that_touches_its_hole_in_one_place_and_a_plain_face_are_as_they_were() {
    let crescent = face(&[circle(0.0, 0.0, 1.0), circle(0.5, 0.0, 0.5).reversed()]);
    let plain = face(&[circle(5.0, 5.0, 1.0)]);
    let given = vec![crescent, plain];
    assert_eq!(parted(given.clone()).unwrap(), given);
}

/// The two upper corners a circle leaves in its square, as one outline: down the left side, over the circle, up the right side and back along the top.
fn upper_corners() -> Run {
    let over = Run { start: p(1.0, 0.0), segs: right_to_left() }.reversed().segs;
    let segs = [vec![Seg::Line(p(-1.0, 0.0))], over, vec![Seg::Line(p(1.0, 1.0)), Seg::Line(p(-1.0, 1.0))]].concat();
    Run { start: p(-1.0, 1.0), segs }
}

/// The areas of the outlines of `path`, the least first.
fn outlines(path: &BezPath) -> Vec<f64> {
    areas(&runs_of(path).iter().map(|ring| face(std::slice::from_ref(ring))).collect::<Vec<_>>())
}

#[test]
fn regions_whose_tips_meet_stay_apart_while_the_one_beside_them_that_narrows_to_nothing_is_cut() {
    let k = 0.552_284_749_830_793_4;
    let corner = (4.0 - PI) / 4.0;
    // The tip of the lower left corner lies a hair to either side of the tip of the upper one, or on it.
    for aside in [0.0, 1.0e-9, -1.0e-9] {
        let at = |x: f64, y: f64| p(x + aside, y);
        let left = Run {
            start: at(-1.0, -1.0),
            segs: vec![Seg::Line(at(0.0, -1.0)), Seg::Cubic(at(-k, -1.0), at(-1.0, -k), at(-1.0, 0.0)), Seg::Line(at(-1.0, -1.0))],
        };
        let right = Run {
            start: p(1.0, -1.0),
            segs: vec![Seg::Line(p(1.0, 0.0)), Seg::Cubic(p(1.0, -k), p(k, -1.0), p(0.0, -1.0)), Seg::Line(p(1.0, -1.0))],
        };
        let two = face(&[left.clone(), right.clone()]);
        assert_eq!(apart(two.clone()), two, "{aside} aside: nothing is to be cut");
        let found = outlines(&apart(face(&[left, right, upper_corners()])));
        assert_eq!(found.len(), 4, "{aside} aside: {found:?}");
        assert!(found.iter().all(|area| (area - corner).abs() < 1.0e-3), "{aside} aside: {found:?}");
    }
}

#[test]
fn a_region_that_touches_its_hole_keeps_it_while_the_one_beside_it_is_cut() {
    let found = outlines(&apart(face(&[circle(5.0, 0.0, 1.0), circle(5.5, 0.0, 0.5).reversed(), upper_corners()])));
    let corner = (4.0 - PI) / 4.0;
    assert_eq!(found.len(), 4, "{found:?}");
    let wanted = [-PI / 4.0, corner, corner, PI];
    assert!(found.iter().zip(wanted).all(|(got, want)| (got - want).abs() < 1.0e-3), "{found:?}");
}
