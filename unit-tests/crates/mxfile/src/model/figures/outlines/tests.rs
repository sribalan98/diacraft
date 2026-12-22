use super::*;

#[test]
fn a_quarter_turn_maps_the_corners_of_the_box_where_the_page_turns_them() {
    // Clockwise on the page: the top-left corner goes to the top-right.
    assert_eq!(orient((0.0, 0.0), Direction::South, (false, false)), (1.0, 0.0));
    assert_eq!(orient((1.0, 0.0), Direction::South, (false, false)), (1.0, 1.0));
    assert_eq!(orient((0.0, 0.0), Direction::West, (false, false)), (1.0, 1.0));
    assert_eq!(orient((0.0, 0.0), Direction::North, (false, false)), (0.0, 1.0));
    assert_eq!(orient((0.25, 0.75), Direction::East, (true, true)), (0.75, 0.25));
    // Four quarters are the identity.
    let mut p = (0.3, 0.8);
    for _ in 0..4 {
        p = orient(p, Direction::South, (false, false));
    }
    assert!((p.0 - 0.3).abs() < 1e-12 && (p.1 - 0.8).abs() < 1e-12);
}
