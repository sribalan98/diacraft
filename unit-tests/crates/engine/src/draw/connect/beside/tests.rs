use super::*;

pub(super) fn course(points: &[P]) -> Course {
    Course::of(points).unwrap()
}

#[test]
fn a_route_between_two_ends_that_face_each_other_gets_a_line_of_its_own_at_its_middle() {
    let upright = course(&[(0.0, 2.0), (0.0, 0.0)]);
    assert_eq!(upright.aside(0.5), [(0.0, 2.0), (0.0, 1.5), (0.5, 1.5), (0.5, 0.5), (0.0, 0.5), (0.0, 0.0)]);
    let back = course(&[(0.0, 0.0), (0.0, 2.0)]);
    assert_eq!(back.aside(0.5), [(0.0, 0.0), (0.0, 0.5), (0.5, 0.5), (0.5, 1.5), (0.0, 1.5), (0.0, 2.0)], "the same side the other way round");
    let bent = course(&[(0.0, 0.0), (2.0, 0.0), (2.0, 1.0), (4.0, 1.0)]);
    assert_eq!(bent.aside(-1.0), [(0.0, 0.0), (1.0, 0.0), (1.0, -0.5), (3.0, -0.5), (3.0, 1.0), (4.0, 1.0)]);
}

#[test]
fn the_corners_beside_a_route_stay_outside_the_boxes_it_joins() {
    // Two boxes of 0.75 by 0.5 whose centres are (0, 0) and (1, 0.75): the route leaves the first on its right and enters the second on its left.
    let route = course(&[(0.375, 0.0), (0.5, 0.0), (0.5, 0.75), (0.625, 0.75)]);
    let inside = |p: &P, centre: P| (p.0 - centre.0).abs() < 0.375 - 1e-9 && (p.1 - centre.1).abs() < 0.25 - 1e-9;
    for by in [0.25, -0.25, 0.5, -0.5, 3.0] {
        let corners = route.aside(by);
        assert!(!corners.iter().any(|p| inside(p, (0.0, 0.0)) || inside(p, (1.0, 0.75))), "{by}: {corners:?}");
    }
}

#[test]
fn a_loop_and_a_route_round_one_side_grow_outward() {
    let round = course(&[(1.0, 0.0), (1.25, 0.0), (1.25, 0.75), (0.5, 0.75), (0.5, 0.5)]);
    assert_eq!(round.aside(0.25), [(1.0, 0.0), (1.5, 0.0), (1.5, 1.0), (0.5, 1.0), (0.5, 0.5)]);
    let below = course(&[(0.0, 0.0), (0.0, -0.25), (3.0, -0.25), (3.0, 0.0)]);
    assert_eq!(below.aside(0.5), [(0.0, 0.0), (0.0, -0.75), (3.0, -0.75), (3.0, 0.0)]);
}

#[test]
fn a_slanted_line_gets_a_line_beside_it_on_the_same_side_both_ways() {
    let (there, back) = (course(&[(0.0, 0.0), (4.0, 4.0)]), course(&[(4.0, 4.0), (0.0, 0.0)]));
    let corners = there.aside(2.0_f64.sqrt());
    let near = |a: P, b: P| (a.0 - b.0).abs() < 1e-9 && (a.1 - b.1).abs() < 1e-9;
    assert!(near(corners[1], (2.0, 0.0)) && near(corners[2], (4.0, 2.0)), "{corners:?}");
    let mut other = back.aside(2.0_f64.sqrt());
    other.reverse();
    assert!(corners.iter().zip(&other).all(|(a, b)| near(*a, *b)), "{corners:?} {other:?}");
}

#[test]
fn a_route_with_one_corner_has_nothing_beside_it() {
    assert_eq!(Course::of(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0)]), None);
    assert_eq!(Course::of(&[(0.0, 0.0)]), None);
}

#[test]
fn labels_of_a_loop_with_an_upright_middle_leg_stand_apart_across() {
    let looped = course(&[(0.0, 0.0), (4.0, 0.0), (4.0, 2.0), (0.0, 2.0)]);
    let label = (2.0, 0.2);
    let mut lanes = Lanes::default();
    let at = |lane: f64| {
        let middle = 2.0 + lane;
        (middle - label.0 / 2.0, middle + label.0 / 2.0)
    };
    let first = at(lanes.next(&looped, label));
    let second = at(lanes.next(&looped, label));
    assert!(second.0 >= first.1, "the two labels overlap: {first:?} {second:?}");
}

#[test]
fn labels_of_a_loop_with_a_level_middle_leg_keep_the_room_of_their_height() {
    let looped = course(&[(0.0, 0.0), (0.0, -2.0), (4.0, -2.0), (4.0, 0.0)]);
    assert_eq!(looped.across((2.0, 0.5)), 0.5);
}
