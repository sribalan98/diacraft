use super::*;

fn near(a: &[f64], b: &[f64]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1.0e-9)
}

#[test]
fn each_mark_is_a_width_shorter_and_the_pattern_begins_half_a_width_later() {
    let (dashes, offset) = inside_caps(vec![16.0, 8.0], 0.0, 2.0);
    assert!(near(&dashes, &[14.0, 10.0]), "{dashes:?}");
    assert!((offset - 23.0).abs() < 1.0e-9, "half a width later is a period less one: {offset}");
    // An offset of the pen moves the pattern as before, then half a width later.
    let (_, offset) = inside_caps(vec![16.0, 8.0], 30.0, 2.0);
    assert!((offset - 5.0).abs() < 1.0e-9, "{offset}");
}

#[test]
fn a_mark_no_longer_than_the_width_is_a_dot_and_the_period_is_kept() {
    for mark in [2.0, 1.5, 0.001] {
        let (dashes, _) = inside_caps(vec![mark, 8.0], 0.0, 2.0);
        assert!(dashes[0] > 0.0 && dashes[0] <= 0.002 + 1.0e-9, "{dashes:?}");
        assert!((dashes[0] + dashes[1] - (mark + 8.0)).abs() < 1.0e-9, "{dashes:?}");
    }
}

#[test]
fn an_odd_pattern_is_written_twice_over() {
    let (dashes, _) = inside_caps(vec![6.0, 4.0, 3.0], 0.0, 1.0);
    // Written twice over: 6 on 4 off, 3 on 6 off, 4 on 3 off, and each mark gives a width of 1 to its gap.
    assert!(near(&dashes, &[5.0, 5.0, 2.0, 7.0, 3.0, 4.0]), "{dashes:?}");
}
