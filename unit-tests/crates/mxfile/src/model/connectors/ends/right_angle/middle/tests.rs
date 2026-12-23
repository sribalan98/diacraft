use super::*;

#[test]
fn a_middle_leg_halfway_below_zero_is_rounded_to_the_greater_px() {
    let a = Rect { x: -100.0, y: 60.0, width: 80.0, height: 40.0 };
    let b = Rect { x: -1.0, y: 230.0, width: 80.0, height: 40.0 };
    assert_eq!(side_to_side((a, a.centre()), (b, b.centre()), None), [Pt { x: -10.0, y: 80.0 }, Pt { x: -10.0, y: 250.0 }]);
}
