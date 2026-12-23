use super::*;

/// A vector, for the tests of a direction: the unit vector at `angle`.
fn unit(angle: f64) -> kurbo::Vec2 {
    kurbo::Vec2::new(angle.cos(), angle.sin())
}

fn turned(angle: f64) -> Affine {
    Affine::translate((3.0, 1.0)) * Affine::rotate(angle)
}

fn flipped_x() -> Affine {
    Affine::translate((3.0, 1.0)) * Affine::scale_non_uniform(-1.0, 1.0)
}

#[test]
fn a_turn_leaves_an_arcs_bow_and_a_flip_of_one_axis_changes_its_sign() {
    let rows = [GeomRow::MoveTo { x: 0.0, y: 0.0 }, GeomRow::ArcTo { x: 2.0, y: 0.0, bow: 0.5 }];
    let by_turn = carry(&rows, (2.0, 1.0), turned(0.7));
    let by_flip = carry(&rows, (2.0, 1.0), flipped_x());
    let bow = |rows: &[CRow]| match rows.get(1) {
        Some(CRow::Arc { bow, .. }) => *bow,
        other => panic!("{other:?}"),
    };
    assert_eq!(bow(&by_turn), 0.5);
    assert_eq!(bow(&by_flip), -0.5);
    // A flip of both axes is a half turn, which leaves it.
    let both = Affine::scale_non_uniform(-1.0, -1.0);
    assert_eq!(bow(&carry(&rows, (2.0, 1.0), both)), 0.5);
}

#[test]
fn an_axis_angle_is_turned_and_reflected_with_the_points() {
    let row = [GeomRow::MoveTo { x: 0.0, y: 0.0 }, GeomRow::EllipticalArcTo { x: 2.0, y: 0.0, mid_x: 1.0, mid_y: 1.0, angle: 0.3, ratio: 2.0 }];
    let angle_of = |map: Affine| match carry(&row, (2.0, 1.0), map).get(1) {
        Some(CRow::EllipticalArc { angle, ratio, .. }) => (*angle, *ratio),
        other => panic!("{other:?}"),
    };
    let (turned_angle, ratio) = angle_of(turned(0.7));
    assert!((turned_angle - 1.0).abs() < 1e-12 && ratio == 2.0);
    let (flipped_angle, _) = angle_of(flipped_x());
    // A reflection about the y axis sends the direction at 0.3 to the direction at pi - 0.3.
    assert!((flipped_angle - (std::f64::consts::PI - 0.3)).abs() < 1e-12, "{flipped_angle}");
    let direction = unit(flipped_angle);
    assert!((direction.x + 0.3_f64.cos()).abs() < 1e-12 && (direction.y - 0.3_f64.sin()).abs() < 1e-12);
}

#[test]
fn relative_rows_are_shares_of_the_original_size_and_become_points() {
    let rows = [
        GeomRow::RelMoveTo { x: 0.5, y: 0.0 },
        GeomRow::RelLineTo { x: 1.0, y: 0.5 },
        GeomRow::RelCubBezTo { x: 1.0, y: 1.0, c1_x: 1.0, c1_y: 0.75, c2_x: 0.75, c2_y: 1.0 },
    ];
    let carried = carry(&rows, (4.0, 2.0), Affine::translate((10.0, 20.0)));
    assert_eq!(carried[0], CRow::Move(Point::new(12.0, 20.0)));
    assert_eq!(carried[1], CRow::Line(Point::new(14.0, 21.0)));
    assert_eq!(carried[2], CRow::Cubic { c1: Point::new(14.0, 21.5), c2: Point::new(13.0, 22.0), to: Point::new(14.0, 22.0) });
}

#[test]
fn an_unreadable_constructor_is_carried_as_what_it_draws_and_an_infinite_line_is_left_out() {
    let rows = [
        GeomRow::MoveTo { x: 0.0, y: 0.0 },
        GeomRow::PolylineTo { x: 1.0, y: 1.0, polyline: None },
        GeomRow::NurbsTo { x: 2.0, y: 2.0, second_last_knot: 0.0, last_weight: 1.0, first_knot: 0.0, first_weight: 1.0, nurbs: None },
        GeomRow::InfiniteLine { x: 0.0, y: 0.0, other_x: 1.0, other_y: 1.0 },
    ];
    let carried = carry(&rows, (2.0, 2.0), Affine::IDENTITY);
    assert_eq!(carried.len(), 3);
    assert_eq!(carried[1], CRow::Line(Point::new(1.0, 1.0)));
    assert_eq!(carried[2], CRow::Move(Point::new(2.0, 2.0)));
}

#[test]
fn a_polyline_in_lengths_and_one_in_shares_are_carried_to_the_same_points() {
    let shares = Polyline { x_is_share: true, y_is_share: true, points: vec![(0.5, 0.5)] };
    let lengths = Polyline { x_is_share: false, y_is_share: false, points: vec![(2.0, 1.0)] };
    let row = |polyline| [GeomRow::PolylineTo { x: 4.0, y: 2.0, polyline: Some(polyline) }];
    assert_eq!(carry(&row(shares), (4.0, 2.0), Affine::IDENTITY), carry(&row(lengths), (4.0, 2.0), Affine::IDENTITY));
}
