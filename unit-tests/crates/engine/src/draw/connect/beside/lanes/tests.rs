use super::super::tests::course;
use super::*;

const NO_LABEL: P = (0.0, 0.0);

#[test]
fn connectors_go_on_either_side_in_turn_with_room_for_their_labels() {
    let upright = course(&[(0.0, 2.0), (0.0, 0.0)]);
    let mut lanes = Lanes::default();
    let places: Vec<f64> = (0..5).map(|_| lanes.next(&upright, NO_LABEL)).collect();
    assert_eq!(places, [0.0, 0.25, -0.25, 0.5, -0.5]);
    let mut lanes = Lanes::default();
    let places: Vec<f64> = [1.0, 2.0, 1.0].map(|width| lanes.next(&upright, (width, 0.2))).to_vec();
    assert_eq!(places, [0.0, 0.5 + GAP + 1.0, -(0.5 + GAP + 0.5)]);
    let round = course(&[(1.0, 0.0), (1.25, 0.0), (1.25, 0.75), (0.5, 0.75), (0.5, 0.5)]);
    let mut lanes = Lanes::default();
    let places: Vec<f64> = (0..3).map(|_| lanes.next(&round, NO_LABEL)).collect();
    assert_eq!(places, [0.0, 0.25, 0.5], "a loop has one side");
}
