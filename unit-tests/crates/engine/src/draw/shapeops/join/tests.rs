use super::*;

fn p(x: f64, y: f64) -> Point {
    Point::new(x, y)
}

fn line(a: (f64, f64), b: (f64, f64)) -> Run {
    Run { start: p(a.0, a.1), segs: vec![Seg::Line(p(b.0, b.1))] }
}

fn joined(runs: &[Run]) -> Vec<Run> {
    let mut steps = STEPS;
    chains(runs, &mut steps).unwrap()
}

fn points(run: &Run) -> Vec<(f64, f64)> {
    std::iter::once(run.start).chain(run.segs.iter().map(Seg::end)).map(|q| (q.x, q.y)).collect()
}

#[test]
fn lines_end_to_end_chain_and_a_line_met_by_its_end_is_turned_round() {
    let out = joined(&[line((0.0, 0.0), (2.0, 0.0)), line((2.0, 0.0), (2.0, 2.0)), line((0.0, 2.0), (2.0, 2.0))]);
    assert_eq!(out.len(), 1);
    assert_eq!(points(&out[0]), [(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)]);
}

#[test]
fn a_chain_whose_ends_meet_is_closed_and_takes_nothing_more() {
    // A third path also starts at (0, 0), where the chain closes: it is another chain.
    let out = joined(&[line((0.0, 0.0), (1.0, 0.0)), line((1.0, 0.0), (1.0, 1.0)), line((1.0, 1.0), (0.0, 0.0)), line((0.0, 0.0), (-1.0, -1.0))]);
    assert_eq!(out.len(), 2);
    assert!(out[0].closed() && !out[1].closed());
    assert_eq!(points(&out[1]), [(0.0, 0.0), (-1.0, -1.0)]);
}

#[test]
fn the_head_grows_when_the_tail_cannot() {
    let out = joined(&[line((1.0, 0.0), (2.0, 0.0)), line((0.0, 0.0), (1.0, 0.0))]);
    assert_eq!(points(&out[0]), [(0.0, 0.0), (1.0, 0.0), (2.0, 0.0)]);
}

#[test]
fn a_gap_just_inside_the_tolerance_joins_and_just_outside_does_not() {
    assert_eq!(joined(&[line((0.0, 0.0), (1.0, 0.0)), line((1.000_009, 0.0), (2.0, 0.0))]).len(), 1);
    assert_eq!(joined(&[line((0.0, 0.0), (1.0, 0.0)), line((1.000_011, 0.0), (2.0, 0.0))]).len(), 2);
    // The same across a cell's edge of the hash: the ends are in different cells.
    assert_eq!(joined(&[line((0.0, 0.0), (0.999_995, 0.0)), line((1.000_004, 0.0), (2.0, 0.0))]).len(), 1);
}

#[test]
fn a_closed_run_passes_through_in_its_place() {
    let square = Run { start: p(5.0, 5.0), segs: vec![Seg::Line(p(6.0, 5.0)), Seg::Line(p(6.0, 6.0)), Seg::Line(p(5.0, 5.0))] };
    let out = joined(&[line((0.0, 0.0), (1.0, 0.0)), square.clone(), line((1.0, 0.0), (1.0, 1.0))]);
    assert_eq!(out.len(), 2);
    assert_eq!(points(&out[0]), [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0)]);
    assert_eq!(out[1], square);
}

#[test]
#[expect(clippy::cast_precision_loss, reason = "the star's path index is a small count up to 5,000, exact in f64")]
fn a_star_of_paths_at_one_point_costs_a_few_steps_for_each_and_not_the_square_of_them() {
    let n = 5_000_usize;
    let runs: Vec<Run> = (0..n).map(|i| line((0.0, 0.0), (1.0 + i as f64, 1.0))).collect();
    let mut steps = STEPS;
    let out = chains(&runs, &mut steps).unwrap();
    // The earliest pair at the centre joins, then the earliest pair of those left, and so on: each chain is two paths.
    assert_eq!(out.len(), n / 2);
    let spent = STEPS - steps;
    assert!(spent < 20 * n as u64, "{spent} steps for {n} paths");
}

#[test]
#[expect(clippy::cast_precision_loss, reason = "the crowd's row index is a small count up to 1,000, exact in f64")]
fn crowded_cells_are_refused_in_words_when_the_steps_run_out() {
    // Two crowds of starts 1.5 MERGE apart, in neighbouring cells: no start of one is within MERGE of a start of the other, and each lookup at one crowd reads the other.
    let n = 1_000_usize;
    let mut runs: Vec<Run> = Vec::new();
    for i in 0..n {
        runs.push(line((0.0, 0.0), (5.0, i as f64)));
        runs.push(line((0.000_015, 0.0), (-5.0, i as f64)));
    }
    // What the hash costs to fill is 2 steps for each of the 2n paths' ends, and a lookup beyond it is a step for each entry it reads.
    let mut steps = 4 * n as u64 + 2_000;
    let error = chains(&runs, &mut steps).unwrap_err();
    assert!(!error.bad_params && error.message.contains("Join would take more than"), "{error:?}");
    let mut enough = STEPS;
    assert!(chains(&runs, &mut enough).is_ok(), "with the steps of a command it is finished");
}
