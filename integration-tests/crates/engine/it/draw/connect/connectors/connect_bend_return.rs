//! Native right-angle return after aligning and then separating two point-glued ends.
use diacraft_engine::{Session, draw};
use serde_json::json;

use crate::draw::shapes::edit::doc;
use crate::draw::shapes::edit_foreign::Dir;
use crate::{blank_session, run};

const START: Point = (3.75, 6.1);
const END: Point = (7.15, 4.3);
const STATION: f64 = 3.897638;
const EPS: f64 = 0.00001;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Mode {
    Free,
    Hand,
    Straight,
    FixedStraight,
}

type Point = (f64, f64);

impl Mode {
    fn straight(self) -> bool {
        matches!(self, Self::Straight | Self::FixedStraight)
    }
}

fn author(mode: Mode) -> Session {
    let mut s = blank_session();
    run(&mut s, "page.size", json!({"width": 11, "height": 8.5}));
    for points in [[[2.650, 5.720], [3.750, 6.480]], [[7.150, 3.920], [8.250, 4.680]]] {
        run(&mut s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": points}));
    }
    run(&mut s, "connector.add", json!({"from": {"id": 1, "point": 3}, "to": {"id": 2, "point": 1}}));
    let style = if mode.straight() { "straight" } else { "right_angle" };
    run(&mut s, "connector.style", json!({"style": style, "ids": [3]}));
    if mode == Mode::FixedStraight {
        run(&mut s, "connector.reroute", json!({"ids": [3], "mode": "never"}));
    }
    if mode == Mode::Hand {
        run(&mut s, "connector.edit_path", json!({"id": 3, "leg": 1, "to": STATION, "snap": false}));
    }
    run(&mut s, "shape.set_text", json!({"id": 3, "text": "Bend return"}));
    s
}

fn vertices(mode: Mode, aligned: bool) -> Vec<Point> {
    if aligned {
        return vec![START, (END.0, START.1)];
    }
    if mode.straight() {
        return vec![START, END];
    }
    let x = if mode == Mode::Hand { STATION } else { 5.45 };
    vec![START, (x, START.1), (x, END.1), END]
}

fn pin(s: &mut Session) -> (Point, f64) {
    let block = run(s, "text.block", json!({"id": 3}));
    // text.block reports counterclockwise in the y-up page. The Windows replay measures clockwise on the displayed page.
    ((block["pin"][0].as_f64().unwrap(), block["pin"][1].as_f64().unwrap()), -block["direction"].as_f64().unwrap())
}

// Measure the pin against the actual route, independently of the expected topology and the engine's stored anchor.
fn project(points: &[Point], pin: Point) -> (f64, f64) {
    let (mut length, mut nearest) = (0.0, (f64::INFINITY, 0.0, 0.0));
    for leg in points.windows(2) {
        let (dx, dy) = (leg[1].0 - leg[0].0, leg[1].1 - leg[0].1);
        let span = dx.hypot(dy);
        let (x, y) = (pin.0 - leg[0].0, pin.1 - leg[0].1);
        let along = ((x * dx + y * dy) / span).clamp(0.0, span);
        let distance = (x - dx * along / span).hypot(y - dy * along / span);
        if distance < nearest.0 {
            nearest = (distance, length + along, (dx * y - dy * x) / span);
        }
        length += span;
    }
    (nearest.1 / length, nearest.2)
}

fn replay(mode: Mode, placed: bool, turn: f64, reopen_aligned: bool) {
    let mut s = author(mode);
    let dir = Dir::new();
    let path = dir.path("return.diacraft");
    let links = doc(&s).page(1).unwrap().connects.clone();
    assert_eq!(links.len(), 2);
    if placed {
        let mid = pin(&mut s).0;
        run(&mut s, "text.block_resize", json!({"id": 3, "x": mid.0 - 0.5, "y": mid.1 - 0.2, "width": 1.0, "height": 0.4}));
        let after_size = pin(&mut s).0;
        // On the asymmetric route these displacements are along and left of the final rightward leg.
        let (dx, dy) = match mode {
            Mode::Hand => (0.35, 0.30),
            Mode::Free => (0.30, -0.35),
            Mode::Straight | Mode::FixedStraight => {
                let (x, y) = (END.0 - START.0, END.1 - START.1);
                (0.0673076923 * x - 0.30 * y / x.hypot(y), 0.0673076923 * y + 0.30 * x / x.hypot(y))
            }
        };
        run(&mut s, "text.block_move", json!({"id": 3, "dx": mid.0 + dx - after_size.0, "dy": mid.1 + dy - after_size.1}));
    }
    if turn != 0.0 {
        run(&mut s, "text.block_rotate", json!({"id": 3, "by": -turn}));
    }
    let (fraction, side) = if placed { (0.5673076923, 0.30) } else { (0.5, 0.0) };
    let check = |s: &mut Session, aligned| {
        let route = draw::connector_path(doc(s), 1, 3).unwrap();
        let (pin, baseline) = pin(s);
        let (along, left) = project(&route.points, pin);
        let expected = vertices(mode, aligned);
        let close = |a: Point, b: Point| (a.0 - b.0).abs() < EPS && (a.1 - b.1).abs() < EPS;
        assert!(
            route.points.len() == expected.len()
                && route.points.iter().zip(&expected).all(|(&a, &b)| close(a, b))
                && (along - fraction).abs() < EPS
                && (left - side).abs() < EPS
                && ((baseline - turn + 180.0).rem_euclid(360.0) - 180.0).abs() < EPS,
            "{mode:?} aligned={aligned} placed={placed} turn={turn} route={route:?} pin={pin:?} fraction={along:.6} left={left:.6} baseline={baseline:.6}"
        );
        let code = match mode {
            Mode::Hand => 3.0,
            Mode::FixedStraight => 2.0,
            Mode::Free | Mode::Straight => 0.0,
        };
        assert_eq!(crate::draw::connect::connectors::connect_style::cell(doc(s), 3, "ConFixedCode").unwrap_or(0.0), code);
        assert_eq!(route.hand_edited, mode == Mode::Hand);
        assert_eq!(route.style, if mode.straight() { draw::PathStyle::Straight } else { draw::PathStyle::RightAngle });
        assert_eq!(doc(s).page(1).unwrap().connects, links);
    };
    check(&mut s, false);
    run(&mut s, "shape.move", json!({"ids": [2], "dx": 0, "dy": 1.8, "snap": false}));
    check(&mut s, true);
    if reopen_aligned {
        run(&mut s, "file.save_as", json!({"path": path}));
        run(&mut s, "file.open", json!({"path": path}));
        check(&mut s, true);
    }
    run(&mut s, "shape.move", json!({"ids": [2], "dx": 0, "dy": -1.8, "snap": false}));
    check(&mut s, false);
    run(&mut s, "file.save_as", json!({"path": dir.path("returned.diacraft")}));
    run(&mut s, "file.open", json!({"path": dir.path("returned.diacraft")}));
    check(&mut s, false);
}

#[test]
fn hand_bend_returns_without_a_save() {
    replay(Mode::Hand, false, 0.0, false);
}

#[test]
fn displaced_hand_bend_returns_without_a_save() {
    replay(Mode::Hand, true, 0.0, false);
}

#[test]
fn hand_bend_returns_after_reopening_the_aligned_drawing() {
    for (placed, turn) in [(false, -30.0), (true, 30.0)] {
        replay(Mode::Hand, placed, turn, true);
    }
}

/// The station a collapsed bend keeps is measured from the begin, so Reverse Ends turns it over: separated again, the middle leg is where it was.
#[test]
fn a_collapsed_bend_comes_back_at_its_station_after_reverse_ends() {
    let mut s = author(Mode::Hand);
    run(&mut s, "shape.move", json!({"ids": [2], "dx": 0, "dy": 1.8, "snap": false}));
    run(&mut s, "connector.reverse_ends", json!({"id": 3}));
    run(&mut s, "shape.move", json!({"ids": [2], "dx": 0, "dy": -1.8, "snap": false}));
    let route = draw::connector_path(doc(&s), 1, 3).unwrap();
    let mut expected = vertices(Mode::Hand, false);
    expected.reverse();
    let close = |(a, b): (&Point, &Point)| (a.0 - b.0).abs() < EPS && (a.1 - b.1).abs() < EPS;
    assert!(route.points.len() == expected.len() && route.points.iter().zip(&expected).all(close), "{:?} against {expected:?}", route.points);
    assert_eq!(crate::check_session(&s), Ok(()));
}

#[test]
fn fixed_straight_label_follows_its_actual_chord() {
    replay(Mode::FixedStraight, false, 0.0, false);
}

#[test]
fn reset_discards_the_station_and_a_newly_fixed_single_leg_stays_one_leg() {
    let mut s = author(Mode::Hand);
    run(&mut s, "shape.move", json!({"ids": [2], "dx": 0, "dy": 1.8, "snap": false}));
    run(&mut s, "connector.reset", json!({"ids": [3]}));
    // Fix the new one-leg route in place. The former middle leg no longer belongs to it.
    run(&mut s, "connector.reroute", json!({"ids": [3], "mode": "on_crossover"}));
    run(&mut s, "shape.move", json!({"ids": [2], "dx": 0, "dy": -1.8, "snap": false}));
    let route = draw::connector_path(doc(&s), 1, 3).unwrap();
    assert!(route.hand_edited);
    assert_eq!(route.points.len(), 2);
    let (pin, baseline) = pin(&mut s);
    assert!((pin.0 - 5.45).abs() < EPS && (pin.1 - 5.20).abs() < EPS && baseline.abs() < EPS);
}

#[test]
fn free_and_straight_controls_return_after_alignment() {
    for mode in [Mode::Free, Mode::Straight] {
        for (placed, turn) in [(false, 0.0), (true, 30.0)] {
            replay(mode, placed, turn, false);
        }
    }
}
