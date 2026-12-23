use super::*;

fn legs(units: Vec<P>, per_inch: f64) -> Legs {
    Legs { key: (1, 1, 1, 7), units, per_inch }
}

/// A handle is at the middle of each leg that is at least 24 points long on the screen (less a half point of slack), and says which way the leg runs.
#[test]
fn a_leg_has_a_handle_at_its_middle_when_it_is_long_enough_on_the_screen() {
    // A Z of 1.25, 2 and 1.25 inches.
    let z = legs(vec![(2.75, 3.0), (4.0, 3.0), (4.0, 5.0), (5.25, 5.0)], 1.0);
    let all = z.handles(96.0);
    assert_eq!(
        all.iter().map(|h| (h.leg, h.at, h.level)).collect::<Vec<_>>(),
        [(0, (3.375, 3.0), true), (1, (4.0, 4.0), false), (2, (4.625, 5.0), true)]
    );
    // At half the zoom the end legs are 60 points and the middle one 96: all three; at a quarter, 30 and 48; at a tenth, 12 and 19: none.
    assert_eq!(z.handles(48.0).len(), 3);
    assert_eq!(z.handles(24.0).len(), 3);
    assert_eq!(z.handles(9.0).len(), 0);
    // A quarter-inch leg at 100% is 24 points, less a hair of rounding: it has one.
    let short = legs(vec![(0.0, 0.0), (0.25 - 1.0e-9, 0.0)], 1.0);
    assert_eq!(short.handles(96.0).len(), 1);
    assert_eq!(short.handles(90.0).len(), 0, "and not at 90 points to an inch");
    // The route in drawing units, two to an inch: the places are in inches.
    let scaled = legs(vec![(0.0, 0.0), (8.0, 0.0), (8.0, 4.0)], 2.0);
    let at: Vec<P> = scaled.handles(96.0).iter().map(|h| h.at).collect();
    assert_eq!(at, [(2.0, 0.0), (4.0, 1.0)]);
    assert_eq!(scaled.line_of(0), Some(0.0));
    assert_eq!(scaled.line_of(1), Some(4.0));
    assert_eq!(scaled.line_of(2), None);
    assert_eq!(scaled.line_of(usize::MAX), None);
}

/// The leg a Shift-arrow key moves is of the kind the key moves across, the nearest the middle of the route, and the first of two the same distance away; none when no
/// leg of that kind has a handle at the zoom.
#[test]
fn the_leg_a_nudge_moves_is_the_one_across_the_key_nearest_the_middle() {
    // A staircase of five legs: level, upright, level, upright, level. The middle of the route is (3, 1).
    let stairs = legs(vec![(0.0, 0.0), (2.0, 0.0), (2.0, 1.0), (4.0, 1.0), (4.0, 2.0), (6.0, 2.0)], 1.0);
    assert_eq!(stairs.nudge_target(96.0, true).map(|h| h.leg), Some(2), "the level leg at the middle");
    assert_eq!(stairs.nudge_target(96.0, false).map(|h| h.leg), Some(1), "the two upright legs are as near: the first");
    // A Z: its upright leg is the only one, and its level ends are as near as each other.
    let z = legs(vec![(2.75, 3.0), (4.0, 3.0), (4.0, 5.0), (5.25, 5.0)], 1.0);
    assert_eq!((z.nudge_target(96.0, false).map(|h| h.leg), z.nudge_target(96.0, true).map(|h| h.leg)), (Some(1), Some(0)));
    // Too far out for a handle on any leg: none.
    assert_eq!(z.nudge_target(9.0, false), None);
    assert_eq!(legs(vec![], 1.0).nudge_target(96.0, true), None);
}

/// No more handles than a person could take hold of, and none at a place that is not a number.
#[test]
fn the_handles_are_capped_and_a_route_that_is_not_a_number_has_none() {
    let long: Vec<P> = (0..2 * MAX_HANDLES + 10).map(|i| if i % 2 == 0 { (i as f64, 0.0) } else { (i as f64 - 1.0, 5.0) }).collect();
    assert_eq!(legs(long, 1.0).handles(96.0).len(), MAX_HANDLES);
    assert!(legs(vec![(0.0, f64::NAN), (5.0, f64::NAN)], 1.0).handles(96.0).is_empty());
    assert!(legs(vec![], 1.0).handles(96.0).is_empty());
    assert!(legs(vec![(0.0, 0.0)], 1.0).handles(96.0).is_empty());
}

/// The Reroute rows of a menu ask in every frame which setting the connectors selected agree on: it is read in one walk of the page, whatever the number of connectors, and not in a
/// search from the top of the page for each of them.
#[test]
fn the_reroute_setting_of_many_connectors_is_read_in_one_walk_of_the_page() {
    const LINES: u32 = 300;
    let mut session = diacraft_engine::Session::new();
    session.execute("file.new", &json!({})).unwrap();
    let page = session.document().unwrap().pages.get(0).unwrap().id;
    let ids: Vec<u32> = (0..LINES)
        .map(|n| {
            let y = 1.0 + f64::from(n) * 0.02;
            let line = session.execute("shape.draw", &json!({"page": page, "tool": "line", "points": [[1.0, y], [3.0, y]]})).unwrap();
            u32::try_from(line["id"].as_u64().unwrap()).unwrap()
        })
        .collect();
    let mut w = egui_kittest::Harness::builder().with_size([1280.0, 900.0]).build_eframe(|_| {
        DiacraftApp::new(session, None).with_inline_pictures(crate::render_worker::bundled_drawer()).with_clock(crate::clock::Clock::manual())
    });
    w.run();
    w.state_mut().select(&ids);
    diacraft_doc::work::reset();
    assert_eq!(w.state().selected_reroute(), Some("freely"), "a line drawn routes freely");
    let visits = diacraft_doc::work::finds_visited();
    assert!(visits <= 4 * u64::from(LINES), "{visits} shapes gone past for {LINES} connectors");
}
