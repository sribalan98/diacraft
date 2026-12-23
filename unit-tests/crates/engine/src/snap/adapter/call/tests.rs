use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI};

use super::super::direction_tests::d;
use super::*;

fn line(axis: Axis, at: f64) -> SnapMark {
    SnapMark::Line { axis, normal: None, at, from: (0.0, 0.0), to: (1.0, 1.0), targets: vec![Target::Guide], shape: None, count: 1, hit: true }
}

fn gap(axis: Axis, value: f64) -> SnapMark {
    SnapMark::Gap { axis, normal: None, from: (0.0, 0.0), to: (1.0, 0.0), value, label: String::new(), chain: 1, own: true, hit: true }
}

fn place() -> SnapMark {
    SnapMark::Place { at: (1.0, 1.0), target: Target::Handle, shape: None, point: None, hit: true }
}

#[test]
fn the_marks_of_an_axis_come_from_the_query_that_found_them_and_the_others_stay() {
    assert_eq!((mark_axis(&line(Axis::X, 1.0)), mark_axis(&gap(Axis::Y, 1.0)), mark_axis(&place())), (Some(Axis::X), Some(Axis::Y), None));
    let first = vec![line(Axis::X, 1.0), line(Axis::Y, 2.0), gap(Axis::Y, 0.5), place()];
    let from = vec![line(Axis::X, 9.0), line(Axis::Y, 3.0), gap(Axis::Y, 0.7), place()];
    // The marks along y are the later query's, the marks along x and the places the first's.
    assert_eq!(with_marks_of(first.clone(), &from, Axis::Y), vec![line(Axis::X, 1.0), place(), line(Axis::Y, 3.0), gap(Axis::Y, 0.7)]);
    assert_eq!(with_marks_of(first.clone(), &from, Axis::X), vec![line(Axis::Y, 2.0), gap(Axis::Y, 0.5), place(), line(Axis::X, 9.0)]);
    // A later query with nothing along the axis takes the first's marks along it away.
    assert_eq!(with_marks_of(first, &[], Axis::Y), vec![line(Axis::X, 1.0), place()]);
}

#[test]
fn the_ranks_are_the_places_of_snaprank_1_from_the_connection_point_to_the_ruler() {
    let order = [
        Target::ConnectionPoint,
        Target::Vertex,
        Target::Handle,
        Target::Intersection,
        Target::Guide,
        Target::Outline,
        Target::Alignment,
        Target::Grid,
        Target::Ruler,
    ];
    let ranks: Vec<u8> = order.iter().map(|t| rank_of(*t)).collect();
    assert_eq!(ranks, [0, 1, 2, 3, 4, 5, 6, 7, 8]);
}

#[test]
fn two_directions_are_one_within_a_billionth_of_a_radian_across_the_half_turn_too() {
    assert!(same_direction(d(1.0), d(1.0)) && same_direction(d(1.0), d(1.0 + 5.0e-10)) && same_direction(d(1.0 + 5.0e-10), d(1.0)));
    assert!(!same_direction(d(1.0), d(1.0 + 2.0e-9)) && !same_direction(d(1.0), d(2.0)) && !same_direction(d(0.0), d(FRAC_PI_2)));
    assert!(same_direction(d(4.0e-10), d(PI - 4.0e-10)) && same_direction(d(PI - 4.0e-10), d(4.0e-10)));
    assert!(!same_direction(d(2.0e-9), d(PI - 2.0e-9)));
}

#[test]
fn the_line_of_an_own_side_is_the_frames_centre_along_the_normal_and_half_its_length_that_way_either_side() {
    // A frame 4 by 2 turned a quarter turn about (3, 5): its x axis runs up the page, so its length along a normal at 0 (x) is its height and along a normal at 90 degrees (y) its width.
    let f = OwnFrame { centre: (3.0, 5.0), width: 4.0, height: 2.0, angle: FRAC_PI_2 };
    let delta = Vec2::new(0.5, 0.25);
    let (x, y) = (d(0.0), d(FRAC_PI_2));
    assert_eq!([cs::Side::Min, cs::Side::Mid, cs::Side::Max].map(|s| own_side_line(&f, delta, x, Some(s))), [2.5, 3.5, 4.5]);
    assert_eq!([cs::Side::Min, cs::Side::Mid, cs::Side::Max].map(|s| own_side_line(&f, delta, y, Some(s))), [3.25, 5.25, 7.25]);
    assert_eq!(own_side_line(&f, delta, x, None), 3.5);
}

#[test]
fn a_frame_turned_an_eighth_of_a_turn_has_its_width_along_a_normal_along_its_x_and_its_height_along_one_along_its_y() {
    // The normal along the frame's own x axis (45 degrees) runs across its width, the one along its own y axis (135 degrees) across its height.
    let f = OwnFrame { centre: (3.0, 5.0), width: 4.0, height: 2.0, angle: FRAC_PI_4 };
    let along = |angle: f64, side: cs::Side| own_side_line(&f, Vec2::new(0.0, 0.0), d(angle), Some(side));
    let r = std::f64::consts::FRAC_1_SQRT_2;
    let (c_x, c_y) = ((3.0 + 5.0) * r, (-3.0 + 5.0) * r);
    assert!((along(FRAC_PI_4, cs::Side::Min) - (c_x - 2.0)).abs() < 1.0e-12 && (along(FRAC_PI_4, cs::Side::Max) - (c_x + 2.0)).abs() < 1.0e-12);
    assert!(
        (along(3.0 * FRAC_PI_4, cs::Side::Min) - (c_y - 1.0)).abs() < 1.0e-12
            && (along(3.0 * FRAC_PI_4, cs::Side::Max) - (c_y + 1.0)).abs() < 1.0e-12
    );
}
