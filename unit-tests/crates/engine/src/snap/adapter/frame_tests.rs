use super::*;

/// The corners, in the order of the shape's own frame, of a `w` by `h` shape whose pin is at its middle at `(5, 5)`, turned `degrees`.
fn corners(w: f64, h: f64, degrees: f64) -> [P; 4] {
    let (s, c) = degrees.to_radians().sin_cos();
    let at = |x: f64, y: f64| (5.0 + (x - w / 2.0) * c - (y - h / 2.0) * s, 5.0 + (x - w / 2.0) * s + (y - h / 2.0) * c);
    [at(0.0, 0.0), at(w, 0.0), at(w, h), at(0.0, h)]
}

#[test]
fn a_rectangle_is_a_frame_of_its_size_at_the_angle_of_its_own_x_edge() {
    let f = frame_of(&corners(2.0, 1.0, 30.0)).unwrap();
    assert!((f.size.width - 2.0).abs() < 1e-12 && (f.size.height - 1.0).abs() < 1e-12, "{f:?}");
    assert!((f.angle - 30.0_f64.to_radians()).abs() < 1e-12 && (f.centre.x - 5.0).abs() < 1e-12 && (f.centre.y - 5.0).abs() < 1e-12, "{f:?}");
    // A shape flipped in x has its own x edge pointing the other way: the angle is a half turn more, the box the same.
    let mut flipped = corners(2.0, 1.0, 0.0);
    flipped.swap(0, 1);
    flipped.swap(2, 3);
    let f = frame_of(&flipped).unwrap();
    assert!((f.angle.abs() - std::f64::consts::PI).abs() < 1e-12 && (f.size.width - 2.0).abs() < 1e-12 && (f.centre.x - 5.0).abs() < 1e-12, "{f:?}");
}

#[test]
fn corners_that_are_no_rectangle_with_a_size_are_no_frame() {
    let p = |a: [(f64, f64); 4]| frame_of(&a);
    // Skewed: the sides are parallel in pairs and not square to each other (the sides are orthogonal in the next one and the quad is no parallelogram).
    assert!(p([(0.0, 0.0), (2.0, 0.0), (2.5, 1.0), (0.5, 1.0)]).is_none());
    assert!(p([(0.0, 0.0), (2.0, 0.0), (2.5, 1.5), (0.0, 1.0)]).is_none());
    // No width, no height, and numbers that are not finite.
    assert!(p([(0.0, 0.0), (0.0, 0.0), (0.0, 1.0), (0.0, 1.0)]).is_none());
    assert!(p([(0.0, 0.0), (2.0, 0.0), (2.0, 0.0), (0.0, 0.0)]).is_none());
    assert!(p([(0.0, 0.0), (f64::NAN, 0.0), (2.0, 1.0), (0.0, 1.0)]).is_none());
    assert!(p([(0.0, 0.0), (f64::INFINITY, 0.0), (f64::INFINITY, 1.0), (0.0, 1.0)]).is_none());
}

#[test]
fn the_sides_of_a_frame_may_be_off_square_by_a_few_billionths_and_not_by_more() {
    // The fourth corner moved along the first side by `e`: the sides' dot is 2 e and the tolerance on it 6 billionths (a billionth of the two sides added, times the
    // longer), and the skew e is held to 3 billionths.
    let shifted = |e: f64| {
        let mut c = corners(2.0, 1.0, 30.0);
        let (s, co) = 30.0_f64.to_radians().sin_cos();
        c[3] = (c[3].0 + e * co, c[3].1 + e * s);
        frame_of(&c)
    };
    assert!(shifted(1.0e-9).is_some() && shifted(2.5e-9).is_some());
    assert!(shifted(1.0e-8).is_none());
}

/// The corners moved by `off` in both coordinates: the sums round as a shape's corners do with its pin that far from the origin.
fn far(c: [P; 4], off: f64) -> [P; 4] {
    c.map(|p| (p.0 + off, p.1 + off))
}

#[test]
fn a_rectangle_far_from_the_origin_is_a_frame_with_the_rounding_of_its_corners_allowed() {
    // The 2 by 0.5 shape turned 30 degrees, with its corners at 1e4 to 1e10 inches: a frame, its size the shape's and its angle within the rounding of its corners.
    for off in [0.0, 1.0e4, 1.0e5, 1.0e6, 1.0e7, 1.0e8, 1.0e9, 1.0e10] {
        let f = frame_of(&far(corners(2.0, 0.5, 30.0), off)).unwrap_or_else(|| panic!("no frame at {off:e}"));
        let slack = 1.0e-9 + 64.0 * f64::EPSILON * off;
        assert!((f.size.width - 2.0).abs() < slack && (f.size.height - 0.5).abs() < slack, "{off:e}: {f:?}");
        assert!((f.angle - 30.0_f64.to_radians()).abs() < slack, "{off:e}: {f:?}");
    }
    // A skew of a thousandth of an inch is no frame there either, and a box smaller than the rounding of its corners has none.
    let mut skewed = far(corners(2.0, 0.5, 30.0), 1.0e8);
    skewed[2].0 += 1.0e-3;
    assert!(frame_of(&skewed).is_none());
    assert!(frame_of(&far(corners(0.001, 0.001, 30.0), 1.0e12)).is_none());
    assert!(frame_of(&far(corners(2.0, 0.5, 30.0), 1.0e300)).is_none());
}

#[test]
fn a_skew_of_the_size_of_a_tolerance_is_a_frame_and_a_larger_one_is_not() {
    // The tolerance is a billionth of the larger of the shape's two sides added and 1 (3 here): 2.5 billionths of a unit is within it, a millionth is not.
    let nudge = |d: f64| frame_of(&[(0.0, 0.0), (2.0, 0.0), (2.0 + d, 1.0), (0.0, 1.0)]);
    assert!(nudge(2.5e-9).is_some() && nudge(0.0).is_some());
    assert!(nudge(1.0e-6).is_none());
}

#[test]
fn the_angle_the_cells_say_is_the_frames_when_the_corners_agree_to_a_millionth_of_a_radian_and_not_otherwise() {
    let a = 30.0_f64.to_radians();
    let c = corners(2.0, 1.0, 30.0);
    // Within a millionth of a radian either way round the corners' angle, and a whole turn more or less: the cells'.
    for cells in [a + 5.0e-7, a - 5.0e-7, a + std::f64::consts::TAU + 5.0e-7, a - std::f64::consts::TAU - 5.0e-7] {
        assert_eq!(frame_from(&c, cells).unwrap().angle, cells, "{cells}");
    }
    // Further off, a half turn off, or no number: the corners' angle, whatever the cells say.
    for cells in [a + 2.0e-6, a - 2.0e-6, a + 0.1, a - 0.1, a + std::f64::consts::PI, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let got = frame_from(&c, cells).unwrap().angle;
        assert!((got - a).abs() < 1.0e-12 && got != cells, "{cells}: {got}");
    }
}

#[test]
fn the_cells_angle_is_taken_far_from_the_origin_by_as_much_as_the_rounding_of_the_corners_over_the_size() {
    // A shape 0.002 inch square turned 30 degrees with its corners at 1e8 inches: the corners are known to 1.5e-8, so their angle is off by more than a millionth of a radian,
    // and the angle of the cells (exact) is taken because the difference is within a few steps of the corners over the size.
    let a = 30.0_f64.to_radians();
    let c = far(corners(0.002, 0.002, 30.0), 1.0e8);
    let from_corners = frame_of(&c).unwrap().angle;
    assert!((from_corners - a).abs() > 1.0e-6, "the corners alone are off: {from_corners} against {a}");
    assert_eq!(frame_from(&c, a).unwrap().angle, a);
    // The cells that are off by more than that rounding allows are not taken, there either.
    assert_eq!(frame_from(&c, a + 0.01).unwrap().angle, from_corners);
}
