use super::*;

#[test]
fn v10_the_cells_are_clamped() {
    let c = Cells::clamped(40.0, 2.0, -0.5, 3.0, 7.0);
    assert_eq!((c.amount, c.line_change, c.fill_change, c.seed), (25, 1.0, 0.0, 7));
    assert!((c.line_weight - 50.0 / 72.0).abs() < 1.0e-12, "a stored 3 is 216 pt and draws 50 pt: {}", c.line_weight);
    assert_eq!(Cells::clamped(-3.0, 0.14, 0.1, -1.0, 0.0).amount, 0);
    assert_eq!(Cells::clamped(2.5, 0.14, 0.1, 0.0, 0.0).amount, 3, "rounded to a whole number");
    assert_eq!(Cells::clamped(2.4, 0.14, 0.1, 0.0, 0.0).amount, 2);
    assert!((Cells::clamped(5.0, 0.14, 0.1, 3.0 / 72.0, 0.0).line_weight - 3.0 / 72.0).abs() < 1.0e-12);
    for (seed, want) in [(65_535.0, 65_535), (65_536.0, 0), (65_537.9, 1), (-1.0, 65_535), (-65_536.0, 0), (1.0e300, 0)] {
        assert_eq!(Cells::clamped(5.0, 0.2, 0.2, 0.0, seed).seed, want, "seed {seed}");
    }
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        let c = Cells::clamped(bad, bad, bad, bad, bad);
        assert_eq!(c, Cells { amount: 5, line_change: 0.0, fill_change: 0.0, line_weight: 0.0, seed: 0 }, "{bad}");
    }
}
