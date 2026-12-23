use super::*;

use super::super::tests::grid;

fn near(a: P, b: P) -> bool {
    (a.0 - b.0).abs() < 1e-9 && (a.1 - b.1).abs() < 1e-9
}

#[test]
fn spaces_are_numbered_from_the_top_odd_on_the_left() {
    let g = grid(12);
    assert!(near(g.middle(1), (1.06, g.height - 1.06)));
    assert!(near(g.middle(2), (2.34, g.height - 1.06)));
    assert!(near(g.middle(11), (1.06, g.height - 1.06 - 5.0 * 0.52)));
    assert!(near(g.middle(12), (2.34, 0.66)), "the last row is 0.66 above the bottom: {:?}", g.middle(12));
    // The sample's 12-space enclosure is 3.4 by 4.32.
    assert!((g.height - 4.32).abs() < 1e-9);
    assert!((grid(8).height - 3.28).abs() < 1e-9);
}

#[test]
fn a_box_twice_as_large_has_spaces_twice_as_far_apart() {
    let mut g = grid(8);
    (g.width, g.height) = (g.width * 2.0, g.height * 2.0);
    assert!(near(g.middle(1), (2.12, g.height - 2.12)));
}
