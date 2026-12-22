use super::*;
use crate::draw::route_scene::LegsState;

const LEVEL: [(f64, f64); 2] = [(0.0, 4.0), (8.0, 4.0)];

fn connector(ours: bool, setting: Reroute, style: PathStyle, legs: &[(f64, f64)]) -> ConnectorFacts {
    let points: Vec<Point> = legs.iter().map(|&(x, y)| Point::new(x, y)).collect();
    ConnectorFacts {
        id: 9,
        ours,
        wired: true,
        rows: points.len(),
        state: LegsState::Read,
        setting,
        style,
        glue: [Some(1), Some(2)],
        legs: points.windows(2).map(|w| (w[0], w[1])).collect(),
    }
}

fn obstacle(x0: f64, y0: f64, x1: f64, y1: f64) -> Obstacle {
    Obstacle { id: 5, rect: Rect { x0, y0, x1, y1 }, pass_level: false, pass_upright: false }
}

#[test]
fn a_connector_goes_round_what_lands_on_it_when_it_is_ours_right_angle_or_curved_and_set_freely_or_as_needed() {
    for (ours, setting, style, want) in [
        (true, Reroute::Freely, PathStyle::RightAngle, true),
        (true, Reroute::AsNeeded, PathStyle::Curved, true),
        (true, Reroute::OnCrossover, PathStyle::RightAngle, false),
        (true, Reroute::Never, PathStyle::RightAngle, false),
        (true, Reroute::Freely, PathStyle::Straight, false),
        (true, Reroute::Freely, PathStyle::CentreToCentre, false),
        (false, Reroute::Freely, PathStyle::RightAngle, false),
    ] {
        assert_eq!(goes_round(&connector(ours, setting, style, &LEVEL)), want, "{ours} {setting:?} {style:?}");
    }
}

#[test]
fn a_shape_lands_on_a_leg_its_box_did_not_meet_before_and_never_on_one_that_holds_an_end() {
    let k = connector(true, Reroute::Freely, PathStyle::RightAngle, &LEVEL);
    let now = obstacle(3.0, 3.5, 5.0, 4.5);
    assert!(lands(&k, &now, None), "it was no obstacle before");
    assert!(lands(&k, &now, Some(&obstacle(3.0, 6.5, 5.0, 7.5))), "it was clear of the leg before");
    assert!(!lands(&k, &now, Some(&obstacle(2.9, 3.5, 4.9, 4.5))), "it met the leg before");
    assert!(!lands(&k, &obstacle(3.0, 4.5, 5.0, 5.5), None), "a box that only touches the leg");
    assert!(!lands(&k, &obstacle(-1.0, 3.0, 1.0, 5.0), None), "a box that holds the begin");
    let through = Obstacle { pass_level: true, ..now };
    assert!(!lands(&k, &through, None), "a box a level leg passes through");
}
