use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI};

use super::*;

pub(super) fn d(angle: f64) -> cs::Direction {
    cs::Direction::new(angle).unwrap()
}

#[test]
fn a_direction_is_a_page_axis_within_a_billionth_of_a_radian_across_the_half_turn_too() {
    // The library's tolerance for two directions to be one (1e-9 radian): x is the normal at 0 and, folded, just under a half turn; y is the one a quarter turn from it.
    for (angle, axis) in [
        (0.0, Some(Axis::X)),
        (5.0e-10, Some(Axis::X)),
        (2.0e-9, None),
        (PI - 5.0e-10, Some(Axis::X)),
        (PI - 2.0e-9, None),
        (FRAC_PI_2, Some(Axis::Y)),
        (FRAC_PI_2 + 5.0e-10, Some(Axis::Y)),
        (FRAC_PI_2 - 5.0e-10, Some(Axis::Y)),
        (FRAC_PI_2 + 2.0e-9, None),
        (FRAC_PI_2 - 2.0e-9, None),
        (0.5, None),
    ] {
        assert_eq!(page_axis(d(angle)), axis, "{angle}");
        assert_eq!(normal_of(d(angle)).is_some(), axis.is_none(), "{angle}");
    }
}

#[test]
fn the_axis_nearer_to_a_direction_is_x_up_to_an_eighth_of_a_turn_and_from_three_eighths_of_one() {
    assert_eq!(axis_back(d(0.1)), Axis::X);
    assert_eq!(axis_back(d(FRAC_PI_4 - 1.0e-6)), Axis::X);
    assert_eq!(axis_back(d(FRAC_PI_4)), Axis::Y);
    assert_eq!(axis_back(d(FRAC_PI_2)), Axis::Y);
    assert_eq!(axis_back(d(3.0 * FRAC_PI_4 - 1.0e-6)), Axis::Y);
    assert_eq!(axis_back(d(3.0 * FRAC_PI_4)), Axis::X);
    assert_eq!(axis_back(d(PI - 0.1)), Axis::X);
}
