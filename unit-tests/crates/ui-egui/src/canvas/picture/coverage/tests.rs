use super::*;

#[test]
fn coverage_holds_within_a_tolerance() {
    let a = Coverage { x0: 0.0, y0: 0.0, x1: 10.0, y1: 8.0 };
    assert!(a.holds(&Coverage { x0: 1.0, y0: 1.0, x1: 9.0, y1: 7.0 }, 0.0));
    assert!(!a.holds(&Coverage { x0: -0.1, y0: 1.0, x1: 9.0, y1: 7.0 }, 0.0));
    assert!(a.holds(&Coverage { x0: -0.1, y0: 1.0, x1: 9.0, y1: 7.0 }, 0.2));
}
