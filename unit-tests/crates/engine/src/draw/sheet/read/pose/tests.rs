use super::*;

fn near(a: P, b: P) -> bool {
    (a.0 - b.0).abs() < 1e-9 && (a.1 - b.1).abs() < 1e-9
}

/// A top-level shape with `PinX` 5, `PinY` 3, `LocPinX` 1, `LocPinY` 0.5 and `Angle` 90 degrees.
fn frame_1(flip_x: bool, flip_y: bool) -> Pose {
    Pose { pin: (5.0, 3.0), loc: (1.0, 0.5), angle: std::f64::consts::FRAC_PI_2, flip_x, flip_y }
}

#[test]
fn a_point_reaches_the_parent_as_the_specifications_vectors_say() {
    // `PAR(PNT(2,1))` is (4.5, 4); with FlipX 1 (4.5, 2); with FlipY 1 (5.5, 4); with both (5.5, 2).
    assert!(near(frame_1(false, false).up((2.0, 1.0)), (4.5, 4.0)));
    assert!(near(frame_1(true, false).up((2.0, 1.0)), (4.5, 2.0)));
    assert!(near(frame_1(false, true).up((2.0, 1.0)), (5.5, 4.0)));
    assert!(near(frame_1(true, true).up((2.0, 1.0)), (5.5, 2.0)));
}

#[test]
fn going_down_undoes_going_up_for_every_pose() {
    for (fx, fy) in [(false, false), (true, false), (false, true), (true, true)] {
        for angle in [0.0, 0.3, std::f64::consts::FRAC_PI_2, 3.0, -2.0] {
            let pose = Pose { pin: (5.0, 3.0), loc: (1.0, 0.5), angle, flip_x: fx, flip_y: fy };
            for p in [(0.0, 0.0), (2.0, 1.0), (-3.5, 7.25)] {
                assert!(near(pose.down(pose.up(p)), p), "{pose:?} {p:?}");
                assert!(near(pose.down_vector(pose.up_vector(p)), p), "a direction goes down as it went up: {pose:?} {p:?}");
            }
        }
    }
    // A direction is turned and flipped but not moved.
    assert!(near(frame_1(false, false).up_vector((1.0, 0.0)), (0.0, 1.0)));
}

#[test]
fn a_pose_with_a_turn_or_a_flip_says_so() {
    assert!(!Pose { pin: (0.0, 0.0), loc: (0.0, 0.0), angle: 0.0, flip_x: false, flip_y: false }.is_turned_or_flipped());
    assert!(frame_1(false, false).is_turned_or_flipped());
    assert!(Pose { pin: (0.0, 0.0), loc: (0.0, 0.0), angle: 0.0, flip_x: true, flip_y: false }.is_turned_or_flipped());
}
