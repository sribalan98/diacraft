//! The bounded fraction search returns the same fraction as the loop over every denominator.

use proptest::prelude::*;
use proptest::test_runner::FileFailurePersistence;

use super::nearest;

/// The effective denominator bounds for zero to five `#` placeholders; zero `#` asks for one.
const DENOMINATORS: [u64; 6] = [1, 9, 99, 999, 9_999, 99_999];

/// The loop over every denominator that the bounded search replaces, kept to compare the two answers.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_precision_loss, reason = "the test's fraction values are small")]
fn old_nearest(x: f64, max_den: u64) -> (u64, u64) {
    let value = x;
    let mut best = (value.round() as u64, 1u64);
    let mut best_gap = f64::INFINITY;
    for d in 1..=max_den {
        let n = (value * d as f64).round();
        let gap = (value - n / d as f64).abs();
        if gap < best_gap - 1e-12 {
            best_gap = gap;
            best = (n as u64, d);
        }
    }
    best
}

fn values() -> impl Strategy<Value = f64> {
    prop_oneof![
        0.0f64..1.0,
        0.0f64..1_000.0,
        proptest::sample::select(vec![
            0.0,
            0.000_001,
            0.000_01,
            0.02,
            0.1,
            0.25,
            0.31,
            0.75,
            0.999,
            1.0 / 3.0,
            2.0 / 3.0,
            0.123_456_789,
            2.4,
            3.2,
            5.37,
            5.5,
            123.456_789,
            12_345.678_9,
        ]),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 1_000,
        failure_persistence: Some(Box::new(FileFailurePersistence::WithSource("proptest-regressions"))),
        ..ProptestConfig::default()
    })]

    #[test]
    fn the_bounded_fraction_search_is_the_old_loop(x in values()) {
        for max_den in DENOMINATORS {
            prop_assert_eq!(
                nearest(x, max_den),
                old_nearest(x, max_den),
                "x = {:?}, max_den = {}",
                x,
                max_den
            );
        }
    }
}
