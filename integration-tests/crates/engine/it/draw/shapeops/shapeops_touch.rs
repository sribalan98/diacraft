//! Paths that touch and do not cross: Trim cuts each of the two in the one place they touch, whichever side of a curve that is on and whatever the size, and makes no shape of the
//! stretch where the two run closer than can be told apart. Fragment, Join, Union, Intersect and Subtract lay shapes that touch together. Numbers are inches on a
//! page of the default scale.

use std::f64::consts::{PI, TAU};

use diacraft_doc::{Document, Shape};
use diacraft_engine::Session;
use kurbo::{BezPath, ParamCurve, Point, Shape as _};
use serde_json::json;

use crate::draw::shapeops::shapeops::{Build, Pt, area, built, doc, flag_of, ids, line, made, pose_map, rect, section_count, session_with};
use crate::draw::shapeops::shapeops_trim::ellipse;
use crate::run;

/// How near a length has to be: a curve is within 1E-4 of the exact one.
const NEAR: f64 = 1.0e-4;

/// The closure tolerance: two points this close are one.
const CLOSURE: f64 = 1.0e-5;

const ROUND: [f64; 9] = [0.0, 30.0, 45.0, 90.0, 135.0, 180.0, 225.0, 270.0, 315.0];

/// The radii regions that only touch are made at: the path library gives them as two, three or four outlines, as the rounding falls.
const RADII: [f64; 6] = [0.1, 0.25, 1.0, 1.5, 3.0, 10.0];

/// What the pieces `made` draw, on the page.
fn paths(d: &Document, made: &[u32]) -> Vec<BezPath> {
    let on_page = |id: &u32| {
        assert_eq!(section_count(d, *id), 1, "a piece is one path");
        let mut path = built(d, *id)[0].1.clone();
        path.apply_affine(pose_map(d, *id));
        path
    };
    made.iter().map(on_page).collect()
}

fn length(path: &BezPath) -> f64 {
    path.perimeter(1.0e-9)
}

/// Trims `shapes`, whose `ID`s are 1 and up, in the order they are in. → the pieces.
fn trimmed(shapes: Vec<Build>) -> (Session, Vec<u32>) {
    let count = shapes.len();
    let mut s = session_with(shapes.into_iter().map(Build::build).collect::<Vec<Shape>>());
    let made = ids(&run(&mut s, "shape.trim", json!({"ids": (1..=count).collect::<Vec<_>>()})), "ids");
    (s, made)
}

/// Asserts that the pieces of `shapes` have the lengths `want`, in any order, and that each is open.
fn assert_pieces(what: &str, shapes: Vec<Build>, want: &[f64]) {
    let (s, made) = trimmed(shapes);
    let mut got: Vec<f64> = paths(doc(&s), &made).iter().map(length).collect();
    let mut want = want.to_vec();
    got.sort_by(f64::total_cmp);
    want.sort_by(f64::total_cmp);
    assert!(got.iter().all(|one| *one > CLOSURE), "{what}: a piece is shorter than the closure tolerance: {got:?}");
    assert_eq!(got.len(), want.len(), "{what}: the pieces are {got:?} long and not {want:?}");
    assert!(got.iter().zip(&want).all(|(a, b)| (a - b).abs() <= NEAR), "{what}: the pieces are {got:?} long and not {want:?}");
    assert!(made.iter().all(|id| flag_of(doc(&s), *id, 0, "NoFill") == 1.0), "{what}: a path that was cut is open");
}

/// `shapes` in the order they stand in and turned round, each time numbered from 1.
fn both_ways(make: &dyn Fn(u32, usize) -> Build, count: usize) -> [Vec<Build>; 2] {
    let numbered = |places: Vec<usize>| places.into_iter().enumerate().map(|(at, which)| make(u32::try_from(at).unwrap() + 1, which)).collect();
    [numbered((0..count).collect()), numbered((0..count).rev().collect())]
}

/// The line `half` long each way that touches the ellipse of the half axes `rx` and `ry` about `centre` at the angle `degrees`, moved `out` of the ellipse.
fn tangent(centre: Pt, (rx, ry): Pt, degrees: f64, half: f64, out: f64) -> (Pt, Pt) {
    let (sin, cos) = degrees.to_radians().sin_cos();
    let (dx, dy) = (-rx * sin, ry * cos);
    let along = dx.hypot(dy);
    let (dx, dy) = (dx / along, dy / along);
    let (x, y) = (centre.0 + rx * cos + dy * out, centre.1 + ry * sin - dx * out);
    ((x - dx * half, y - dy * half), (x + dx * half, y + dy * half))
}

fn oval(id: u32, (cx, cy): Pt, (rx, ry): Pt) -> Build {
    ellipse(id, (cx - rx, cy - ry, cx + rx, cy + ry))
}

#[test]
fn a_line_that_touches_a_circle_or_an_ellipse_is_cut_in_two_and_the_curve_once_on_every_side_and_at_every_size() {
    let centre = (12.0, 12.0);
    for size in [(0.1, 0.1), (1.0, 1.0), (10.0, 10.0), (2.0, 1.0)] {
        let around = length(&kurbo::Ellipse::new(centre, size, 0.0).to_path(1.0e-9));
        let half = 1.5 * size.0;
        for degrees in ROUND {
            let (from, to) = tangent(centre, size, degrees, half, 0.0);
            for shapes in both_ways(&|id, which| if which == 0 { oval(id, centre, size) } else { line(id, from, to) }, 2) {
                assert_pieces(&format!("the half axes {size:?} touched at {degrees} degrees"), shapes, &[around, half, half]);
            }
        }
    }
}

#[test]
fn a_circle_in_a_square_is_cut_in_four_where_it_touches_the_sides_and_so_is_the_square() {
    for r in [0.1, 1.0, 10.0] {
        let quarter = PI * r / 2.0;
        let make = |id, which| if which == 0 { rect(id, (1.0, 1.0, 1.0 + 2.0 * r, 1.0 + 2.0 * r)) } else { oval(id, (1.0 + r, 1.0 + r), (r, r)) };
        for shapes in both_ways(&make, 2) {
            assert_pieces(&format!("a circle of radius {r}"), shapes, &[quarter, quarter, quarter, quarter, 2.0 * r, 2.0 * r, 2.0 * r, 2.0 * r]);
        }
    }
}

#[test]
fn two_circles_that_touch_from_outside_or_inside_are_each_cut_once() {
    for degrees in ROUND {
        let (sin, cos) = degrees.to_radians().sin_cos();
        for (what, r, apart) in [("outside", 0.5, 1.5), ("inside", 0.5, 0.5), ("inside, nearly as large", 0.9, 0.1)] {
            let other = (4.0 + cos * apart, 4.0 + sin * apart);
            let make = |id, which| if which == 0 { oval(id, (4.0, 4.0), (1.0, 1.0)) } else { oval(id, other, (r, r)) };
            for shapes in both_ways(&make, 2) {
                assert_pieces(&format!("{what} at {degrees} degrees"), shapes, &[TAU, TAU * r]);
            }
        }
    }
}

#[test]
fn a_line_that_ends_where_it_touches_a_circle_is_whole_and_the_circle_is_cut_once() {
    for degrees in ROUND {
        // The line may end a little before the place it touches or after it: its end is on the circle within the closure tolerance.
        for past in [0.0, 0.002, -0.002] {
            let (from, to) = tangent((4.0, 4.0), (1.0, 1.0), degrees, 2.0, 0.0);
            let share = (2.0 + past) / 4.0;
            let end = (from.0 + (to.0 - from.0) * share, from.1 + (to.1 - from.1) * share);
            for (what, begin, stop) in [("its end", from, end), ("its start", end, from)] {
                let make = |id, which| if which == 0 { oval(id, (4.0, 4.0), (1.0, 1.0)) } else { line(id, begin, stop) };
                for shapes in both_ways(&make, 2) {
                    assert_pieces(&format!("{what}, {past} past the touch at {degrees} degrees"), shapes, &[TAU, 2.0 + past]);
                }
            }
        }
    }
}

#[test]
fn a_line_as_near_to_a_circle_as_the_closure_tolerance_touches_it_from_either_side_and_one_farther_crosses_it_or_misses_it() {
    for degrees in ROUND {
        let shapes = |out: f64| {
            let (from, to) = tangent((4.0, 4.0), (1.0, 1.0), degrees, 2.0, out);
            vec![oval(1, (4.0, 4.0), (1.0, 1.0)), line(2, from, to)]
        };
        for out in [5.0e-6, -5.0e-6] {
            assert_pieces(&format!("{out} outside at {degrees} degrees"), shapes(out), &[TAU, 2.0, 2.0]);
        }
        // Outside the tolerance the two are apart: the circle stays closed and the line whole.
        let (s, made) = trimmed(shapes(3.0e-5));
        assert_eq!(made.len(), 2, "{degrees} degrees");
        assert_eq!((flag_of(doc(&s), made[0], 0, "NoFill"), flag_of(doc(&s), made[1], 0, "NoFill")), (0.0, 1.0));
        // Inside it the line crosses the circle in two places, and both stretches between them are kept: they part by more than the tolerance.
        let depth = 3.0e-5_f64;
        let chord = 2.0 * (2.0 * depth - depth * depth).sqrt();
        let side = 2.0 - chord / 2.0;
        assert_pieces(&format!("a chord at {degrees} degrees"), shapes(-depth), &[TAU - chord, chord, side, chord, side]);
    }
}

#[test]
fn a_path_that_crosses_where_two_touch_cuts_all_three_there() {
    // A circle in a square and a cross through the middle: every side of the square, the circle and an arm of the cross meet in one place.
    let lines = [((2.0, 0.0), (2.0, 4.0)), ((0.0, 2.0), (4.0, 2.0))];
    let make = |id, which| match which {
        0 => rect(id, (1.0, 1.0, 3.0, 3.0)),
        1 => oval(id, (2.0, 2.0), (1.0, 1.0)),
        other => line(id, lines[other - 2].0, lines[other - 2].1),
    };
    let mut want = vec![1.0; 8];
    want.extend([PI / 2.0; 4]);
    want.extend([2.0; 4]);
    for shapes in both_ways(&make, 4) {
        assert_pieces("a cross through the touches", shapes, &want);
    }
}

#[test]
fn a_path_that_crosses_beside_a_touch_is_cut_where_it_crosses_and_not_at_the_touch() {
    // The upright line crosses 0.003 beside the place the level one touches, where the circle is 4.5E-6 under it.
    let x = 2.003;
    let (low, high) = (2.0 - (1.0 - 0.003_f64 * 0.003).sqrt(), 2.0 + (1.0 - 0.003_f64 * 0.003).sqrt());
    let make = |id, which| match which {
        0 => oval(id, (2.0, 2.0), (1.0, 1.0)),
        1 => line(id, (0.0, 3.0), (4.0, 3.0)),
        _ => line(id, (x, 0.0), (x, 4.0)),
    };
    for shapes in both_ways(&make, 3) {
        assert_pieces("a line beside the touch", shapes, &[PI - 0.006, PI + 0.006, x, 4.0 - x, low, high - low, 4.0 - high]);
    }
}

#[test]
fn the_pieces_of_a_path_cut_by_touches_and_crossings_come_in_path_order_from_its_first_cut() {
    // The circle starts at its right and runs anticlockwise. The slanted line touches it at 45 degrees, before the upright line crosses it at 60 and 300.
    let (from, to) = tangent((2.0, 2.0), (1.0, 1.0), 45.0, 1.0, 0.0);
    let make = |id, which| match which {
        0 => oval(id, (2.0, 2.0), (1.0, 1.0)),
        1 => line(id, from, to),
        _ => line(id, (2.5, 0.0), (2.5, 4.0)),
    };
    for (what, shapes) in ["the circle first", "the circle last"].into_iter().zip(both_ways(&make, 3)) {
        let (s, made) = trimmed(shapes);
        assert_eq!(made.len(), 10, "{what}: the circle in three, the line that touches in three, the upright one in four");
        let arcs: Vec<f64> = paths(doc(&s), &made)
            .iter()
            .filter(|path| path.segments().all(|seg| (seg.eval(0.5).distance(Point::new(2.0, 2.0)) - 1.0).abs() < 1.0e-6))
            .map(|path| {
                let start = path.segments().next().unwrap().start();
                (start.y - 2.0).atan2(start.x - 2.0).to_degrees().rem_euclid(360.0)
            })
            .collect();
        let near = arcs.len() == 3 && arcs.iter().zip([45.0, 60.0, 300.0]).all(|(got, want)| (got - want).abs() < 1.0e-2);
        assert!(near, "{what}: the arcs start at {arcs:?} degrees");
    }
}

#[test]
fn a_short_line_that_lies_along_a_curve_from_end_to_end_is_no_touch_and_leaves_no_stray_piece() {
    // The whole line is within the closure tolerance of the circle: the two never part, and both come back whole.
    let make = |id, which| if which == 0 { oval(id, (2.0, 2.0), (1.0, 1.0)) } else { line(id, (1.998, 3.0), (2.002, 3.0)) };
    for (circle, shapes) in both_ways(&make, 2).into_iter().enumerate() {
        let (s, made) = trimmed(shapes);
        assert_eq!(made.len(), 2);
        let lengths: Vec<f64> = paths(doc(&s), &made).iter().map(length).collect();
        assert!((lengths[circle] - TAU).abs() <= NEAR && (lengths[1 - circle] - 0.004).abs() <= NEAR, "{lengths:?}");
        assert_eq!((flag_of(doc(&s), made[circle], 0, "NoFill"), flag_of(doc(&s), made[1 - circle], 0, "NoFill")), (0.0, 1.0));
    }
}

#[test]
fn a_circle_drawn_more_than_once_is_one_path_and_is_cut_only_where_another_meets_it() {
    // Drawn again, and drawn from the opposite corner, which starts the path on the other side.
    let again = |id, turned: bool| ellipse(id, if turned { (3.0, 3.0, 1.0, 1.0) } else { (1.0, 1.0, 3.0, 3.0) });
    for turned in [false, true] {
        let (s, made) = trimmed(vec![again(1, false), again(2, turned), again(3, false)]);
        assert_eq!(made.len(), 1, "nothing meets the circle");
        assert!((length(&paths(doc(&s), &made)[0]) - TAU).abs() <= NEAR);
        assert_eq!(flag_of(doc(&s), made[0], 0, "NoFill"), 0.0, "a path nothing cuts is closed");
        let touching = |id| line(id, (0.0, 3.0), (4.0, 3.0));
        assert_pieces("a line touches", vec![again(1, false), again(2, turned), touching(3)], &[TAU, 2.0, 2.0]);
        assert_pieces("a line between touches", vec![again(1, false), touching(2), again(3, turned)], &[TAU, 2.0, 2.0]);
        let through = |id| line(id, (0.0, 2.0), (4.0, 2.0));
        assert_pieces("a line crosses", vec![again(1, false), again(2, turned), through(3)], &[PI, PI, 1.0, 2.0, 1.0]);
    }
}

#[test]
fn a_circle_in_a_square_fragments_into_the_circle_and_the_four_corners() {
    for r in [0.1, 1.0, 10.0] {
        let make = |id, which| if which == 0 { rect(id, (1.0, 1.0, 1.0 + 2.0 * r, 1.0 + 2.0 * r)) } else { oval(id, (1.0 + r, 1.0 + r), (r, r)) };
        for shapes in both_ways(&make, 2) {
            let mut s = session_with(shapes.into_iter().map(Build::build).collect());
            let made = ids(&run(&mut s, "shape.fragment", json!({"ids": [1, 2]})), "ids");
            let mut areas: Vec<f64> = made.iter().map(|id| area(doc(&s), *id) / (r * r)).collect();
            areas.sort_by(f64::total_cmp);
            let corner = (4.0 - PI) / 4.0;
            let near = areas.len() == 5 && areas.iter().zip([corner, corner, corner, corner, PI]).all(|(got, want)| (got - want).abs() < 1.0e-3);
            assert!(near, "radius {r}: the areas in squares of the radius are {areas:?}");
        }
    }
}

#[test]
fn a_circle_in_a_square_joins_into_one_shape_with_both_paths_whole() {
    let make = |id, which| if which == 0 { rect(id, (1.0, 1.0, 3.0, 3.0)) } else { oval(id, (2.0, 2.0), (1.0, 1.0)) };
    for shapes in both_ways(&make, 2) {
        let mut s = session_with(shapes.into_iter().map(Build::build).collect());
        let id = made(&run(&mut s, "shape.join", json!({"ids": [1, 2]})));
        assert_eq!(section_count(doc(&s), id), 2, "Join chains paths whose ends meet and cuts none");
        let mut lengths: Vec<f64> = built(doc(&s), id).iter().map(|(_, stroke, _)| length(stroke)).collect();
        lengths.sort_by(f64::total_cmp);
        assert!((lengths[0] - TAU).abs() <= NEAR && (lengths[1] - 8.0).abs() <= NEAR, "{lengths:?}");
        assert!((0..2).all(|ix| flag_of(doc(&s), id, ix, "NoFill") == 0.0), "both are closed");
    }
}

/// Asserts that the shape `id` is the four corners a circle of the radius `r` leaves in its square and `more` sections beside them, a section for each corner.
fn assert_corners(d: &Document, id: u32, r: f64, more: usize, what: &str) {
    let mut areas: Vec<f64> = built(d, id).iter().map(|(_, path, _)| path.area().abs() / (r * r)).collect();
    areas.sort_by(f64::total_cmp);
    assert_eq!(areas.len(), 4 + more, "{what} at radius {r}: the sections cover {areas:?} squares of the radius");
    let corner = (4.0 - PI) / 4.0;
    assert!(
        areas.iter().take(4).all(|got| (got - corner).abs() < 1.0e-3),
        "{what} at radius {r}: the sections cover {areas:?} squares of the radius"
    );
}

/// A square and the circle in it, 1 and 2, of the radius `r`.
fn square_and_circle(r: f64) -> Vec<Build> {
    vec![rect(1, (1.0, 1.0, 1.0 + 2.0 * r, 1.0 + 2.0 * r)), oval(2, (1.0 + r, 1.0 + r), (r, r))]
}

#[test]
fn a_circle_taken_out_of_its_square_leaves_a_section_for_each_corner_and_each_is_offset_by_itself() {
    for r in RADII {
        let mut s = session_with(square_and_circle(r).into_iter().map(Build::build).collect());
        run(&mut s, "shape.subtract", json!({"ids": [1, 2]}));
        assert_corners(doc(&s), 1, r, 0, "Subtract");
        // An outer and an inner path of each corner.
        let made = ids(&run(&mut s, "shape.offset", json!({"ids": [1], "distance": 0.02 * r})), "ids");
        assert_eq!(made.len(), 8, "radius {r}");
        assert!(made.iter().all(|id| section_count(doc(&s), *id) == 1), "radius {r}: each is one path");
    }
}

#[test]
fn corners_that_only_touch_stay_a_section_each_in_a_union_and_an_intersection() {
    for r in RADII {
        // One shape of a square and its circle covers the corners, by the rule of odd crossings.
        let far = (1.0 + 3.0 * r, 1.0, 1.0 + 4.0 * r, 1.0 + r);
        let round = (1.0 - r / 2.0, 1.0 - r / 2.0, 1.0 + 2.5 * r, 1.0 + 2.5 * r);
        for (op, other, more) in [("shape.union", far, 1), ("shape.intersect", round, 0)] {
            let mut shapes = square_and_circle(r);
            shapes.push(rect(3, other));
            let mut s = session_with(shapes.into_iter().map(Build::build).collect());
            let corners = made(&run(&mut s, "shape.join", json!({"ids": [1, 2]})));
            let id = made(&run(&mut s, op, json!({"ids": [corners, 3]})));
            assert_corners(doc(&s), id, r, more, op);
        }
    }
}
