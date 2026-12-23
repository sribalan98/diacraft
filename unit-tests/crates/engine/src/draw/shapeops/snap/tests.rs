use super::*;

fn p(x: f64, y: f64) -> Point {
    Point::new(x, y)
}

fn line(a: (f64, f64), b: (f64, f64)) -> Run {
    Run { start: p(a.0, a.1), segs: vec![Seg::Line(p(b.0, b.1))] }
}

fn snapped(runs: &mut [Run]) -> usize {
    let mut steps = STEPS;
    snap_ends(runs, &mut steps).unwrap()
}

#[test]
fn an_end_just_short_of_a_line_goes_onto_it_and_one_farther_does_not() {
    let mut runs = [line((0.0, 0.0), (4.0, 0.0)), line((2.0, 0.000_005), (2.0, 2.0))];
    assert_eq!(snapped(&mut runs), 1);
    assert_eq!(runs[1].start, p(2.0, 0.0));
    assert_eq!(runs[0], line((0.0, 0.0), (4.0, 0.0)), "the line it touched is as it was");
    let mut far = [line((0.0, 0.0), (4.0, 0.0)), line((2.0, 0.000_02), (2.0, 2.0))];
    assert_eq!(snapped(&mut far), 0);
    assert_eq!(far[1].start, p(2.0, 0.000_02));
}

#[test]
fn the_end_of_a_path_goes_onto_a_curve_and_the_finish_of_a_path_moves_as_well_as_the_start() {
    let arch = Run { start: p(0.0, 0.0), segs: vec![Seg::Cubic(p(1.0, 2.0), p(3.0, 2.0), p(4.0, 0.0))] };
    // The middle of the arch is at (2, 1.5).
    let mut runs = [arch, line((2.0, 3.0), (2.0, 1.500_004))];
    assert_eq!(snapped(&mut runs), 1);
    let Seg::Line(end) = runs[1].segs[0] else { panic!("a line") };
    assert!((end.x - 2.0).abs() < 1e-6 && (end.y - 1.5).abs() < 1e-6, "{end:?}");
}

#[test]
fn two_ends_that_meet_end_to_end_stay_and_a_path_does_not_snap_to_the_end_it_has() {
    let mut runs = [line((0.0, 0.0), (1.0, 0.0)), line((1.000_004, 0.0), (2.0, 0.0))];
    assert_eq!(snapped(&mut runs), 0, "an end meeting an end cuts nothing");
    // A segment shorter than the tolerance at the end of a polyline is not a path the end touches.
    let mut tiny = [Run { start: p(0.0, 0.0), segs: vec![Seg::Line(p(1.0, 0.0)), Seg::Line(p(1.000_003, 0.0))] }];
    assert_eq!(snapped(&mut tiny), 0);
}

#[test]
fn an_end_near_a_vertex_of_a_ring_goes_to_the_vertex() {
    let ring = Run { start: p(0.0, 0.0), segs: vec![Seg::Line(p(2.0, 0.0)), Seg::Line(p(2.0, 2.0)), Seg::Line(p(0.0, 2.0)), Seg::Line(p(0.0, 0.0))] };
    let mut runs = [ring, line((5.0, -3.0), (2.000_004, -0.000_003))];
    assert_eq!(snapped(&mut runs), 1);
    assert_eq!(runs[1].segs[0], Seg::Line(p(2.0, 0.0)), "onto the corner, which is where the ring's two edges meet");
}

#[test]
fn a_path_that_touches_itself_farther_along_is_snapped_and_a_closed_ring_is_left_alone() {
    // A "6": the end comes back to just short of the first segment.
    let six =
        Run { start: p(0.0, 0.0), segs: vec![Seg::Line(p(4.0, 0.0)), Seg::Line(p(4.0, 4.0)), Seg::Line(p(1.0, 4.0)), Seg::Line(p(1.0, 0.000_004))] };
    let mut runs = [six];
    assert_eq!(snapped(&mut runs), 1);
    assert_eq!(runs[0].end(), p(1.0, 0.0));
    let ring = Run { start: p(0.0, 0.0), segs: vec![Seg::Line(p(2.0, 0.0)), Seg::Line(p(2.0, 2.0)), Seg::Line(p(0.0, 0.0))] };
    let mut rings = [ring.clone(), line((1.0, -5.0), (1.0, -0.000_004))];
    assert_eq!(snapped(&mut rings), 1, "the line's end goes onto the ring");
    assert_eq!(rings[0], ring, "and the ring, which has no open end, is as it was");
}

#[test]
fn the_steps_of_a_crowd_are_counted_and_the_command_is_refused_when_they_run_out() {
    // 3,000 short segments in one cell and 3,000 open ends in the same cell, none within the tolerance of one: every end looks at every segment.
    let mut runs: Vec<Run> = (0..3_000).map(|i| line((f64::from(i) * 1e-9, 0.0), (f64::from(i) * 1e-9, 4.0e-5))).collect();
    runs.push(line((0.0, 2.0e-5 + 5.0e-5), (3.0e-6, 1.0)));
    let mut steps = 50_000;
    let error = snap_ends(&mut runs, &mut steps).unwrap_err();
    assert!(!error.bad_params && error.message.contains("Trim would take more than"), "{error:?}");
}
