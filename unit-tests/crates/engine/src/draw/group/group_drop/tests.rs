use super::*;

const SQUARE: [P; 4] = [(0.0, 0.0), (2.0, 0.0), (2.0, 1.0), (0.0, 1.0)];

/// A point is held inside a box and on its edge, and not outside, whichever way round the corners go; a box with no area holds nothing.
#[test]
fn a_box_holds_the_points_inside_it_and_on_its_edge() {
    assert!(holds(&SQUARE, (1.0, 0.5)));
    assert!(holds(&SQUARE, (0.0, 0.0)) && holds(&SQUARE, (2.0, 0.5)));
    assert!(!holds(&SQUARE, (2.01, 0.5)) && !holds(&SQUARE, (1.0, -0.01)));
    let backwards = [SQUARE[3], SQUARE[2], SQUARE[1], SQUARE[0]];
    assert!(holds(&backwards, (1.0, 0.5)) && !holds(&backwards, (3.0, 0.5)));
    let turned = [(1.0, 0.0), (2.0, 1.0), (1.0, 2.0), (0.0, 1.0)];
    assert!(holds(&turned, (1.0, 1.0)) && !holds(&turned, (0.1, 0.1)), "a box turned a quarter-eighth holds by its own sides");
    assert!(!holds(&[(1.0, 1.0); 4], (1.0, 1.0)), "no area, no hold");
    assert!(!holds(&[(0.0, 0.0), (f64::NAN, 0.0), (1.0, 1.0), (0.0, 1.0)], (0.5, 0.5)), "a corner that is no number holds nothing");
}
