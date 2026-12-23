use super::order::restack;
use super::*;

fn flags(picked: &[usize], n: usize) -> Vec<bool> {
    (0..n).map(|i| picked.contains(&i)).collect()
}

fn level(bands: &[i64]) -> Vec<Option<i64>> {
    bands.iter().map(|b| Some(*b)).collect()
}

#[test]
fn an_angle_is_kept_from_just_over_minus_pi_to_pi_with_a_quarter_exact() {
    assert_eq!(tidy_angle(0.0), 0.0);
    assert_eq!(tidy_angle(TAU), 0.0);
    assert_eq!(tidy_angle(-0.0), 0.0);
    assert!(tidy_angle(-0.0).is_sign_positive());
    assert_eq!(tidy_angle(FRAC_PI_2 + 1.0e-12), FRAC_PI_2);
    // The quarters, whatever they are given as: exact, and in the range.
    assert_eq!(tidy_angle(-FRAC_PI_2), -FRAC_PI_2);
    assert_eq!(tidy_angle(3.0 * FRAC_PI_2), -FRAC_PI_2);
    assert_eq!(tidy_angle(5.0 * FRAC_PI_2), FRAC_PI_2);
    assert_eq!(tidy_angle(PI), PI);
    assert_eq!(tidy_angle(-PI), PI, "half a turn is +pi, the top of the range");
    assert_eq!(tidy_angle(PI + 1.0e-12), PI);
    assert_eq!(tidy_angle(-PI - 1.0e-12), PI);
    // Not a quarter: wrapped to the range, a turn past half the way round is a negative one.
    assert!((tidy_angle(-0.3) + 0.3).abs() < 1.0e-15);
    assert!((tidy_angle(TAU - 0.3) + 0.3).abs() < 1.0e-12);
    assert!((tidy_angle(PI + 0.5) - (0.5 - PI)).abs() < 1.0e-12);
    assert!((tidy_angle(PI - 0.5) - (PI - 0.5)).abs() < 1.0e-12);
    assert_eq!(tidy_angle(0.5), 0.5);
    for a in [-1.0e5, -7.0, -3.2, -3.0, 0.1, 3.0, 3.2, 7.0, 1.0e5] {
        let t = tidy_angle(a);
        assert!(t > -PI && t <= PI, "{a} gives {t}");
        assert!(same_angle(t, a), "{a} gives {t}, another turn");
    }
    // Within a billionth of a radian of a quarter turn is that quarter turn, and the noise of the arithmetic is nothing.
    assert_eq!(tidy_angle(f64::MIN_POSITIVE), 0.0);
    assert_eq!(tidy_angle(6.123_233_995_736_766e-17), 0.0);
    assert_ne!(tidy_angle(2.0e-9), 0.0);
}

#[test]
fn an_angle_is_written_with_the_digits_a_file_holds() {
    assert_eq!(angle_text(FRAC_PI_2), "1.5707963267949");
    assert_eq!(angle_text(0.0), "0");
    assert_eq!(angle_text(-0.0), "0");
    assert_eq!(angle_text(PI), "3.1415926535898");
    assert_eq!(angle_text(-FRAC_PI_2), "-1.5707963267949");
    assert_eq!(angle_text(f64::NAN), "0");
}

#[test]
fn two_angles_a_whole_turn_apart_are_the_same_turn_and_the_sameness_is_the_snap() {
    assert!(same_angle(0.0, TAU));
    assert!(same_angle(-0.5, TAU - 0.5));
    assert!(same_angle(1.0, 1.0 + 1.0e-14));
    assert!(!same_angle(1.0, 1.001));
    // 89.9999999999 degrees is snapped to 90, and is the same angle as 90: a turn of nothing on it writes nothing.
    let nearly = 89.999_999_999_9_f64.to_radians();
    assert_eq!(tidy_angle(nearly), FRAC_PI_2);
    assert!(same_angle(nearly, tidy_angle(nearly)));
    // The edge is the one number: just inside it snaps and is the same, just outside neither.
    assert_eq!(tidy_angle(FRAC_PI_2 + 0.9 * SAME_ANGLE), FRAC_PI_2);
    assert!(same_angle(FRAC_PI_2 + 0.9 * SAME_ANGLE, FRAC_PI_2));
    assert_ne!(tidy_angle(FRAC_PI_2 + 1.1 * SAME_ANGLE), FRAC_PI_2);
    assert!(!same_angle(FRAC_PI_2 + 1.1 * SAME_ANGLE, FRAC_PI_2));
}

#[test]
fn only_a_bound_or_setatref_formula_passes_the_number_on() {
    for yes in ["BOUND(0,0,6.28,-6.28,6.28)", " setatref(Sheet.2!Angle)", "SETATREF(ThePage!User.X)"] {
        assert!(passes_the_number_on(yes), "{yes}");
    }
    for no in ["30 deg", "GUARD(0)", "ATAN2(EndY-BeginY,EndX-BeginX)", "BOUNDS", ""] {
        assert!(!passes_the_number_on(no), "{no}");
    }
}

#[test]
fn front_puts_the_chosen_just_before_the_first_higher_band_in_the_order_they_had() {
    // Bands 0, 0, 25000: the first to the front is behind the third.
    assert_eq!(restack(&flags(&[0], 3), &level(&[0, 0, 25_000]), Stack::Front), [1, 0, 2]);
    // All in one band: the end of the list, in their order.
    assert_eq!(restack(&flags(&[1, 0], 4), &level(&[0; 4]), Stack::Front), [2, 3, 0, 1]);
    // Two bands apiece: each to the end of its own.
    let bands = level(&[0, 0, 5, 5, 9]);
    assert_eq!(restack(&flags(&[0, 2], 5), &bands, Stack::Front), [1, 0, 3, 2, 4]);
    // Already at the front: the same order.
    assert_eq!(restack(&flags(&[3], 4), &level(&[0; 4]), Stack::Front), [0, 1, 2, 3]);
    assert_eq!(restack(&[], &[], Stack::Front), Vec::<usize>::new());
}

#[test]
fn a_shape_with_no_band_goes_to_the_very_front_and_stops_nobody() {
    let bands = vec![Some(0), None, Some(25_000), Some(0)];
    assert_eq!(restack(&flags(&[1], 4), &bands, Stack::Front), [0, 2, 3, 1]);
    // A banded shape goes past the unbanded one, but not the higher band.
    assert_eq!(restack(&flags(&[0], 4), &bands, Stack::Front), [1, 0, 2, 3]);
    assert_eq!(restack(&flags(&[1], 4), &bands, Stack::Back), [1, 0, 2, 3]);
}

#[test]
fn back_is_front_the_other_way_round() {
    assert_eq!(restack(&flags(&[2], 3), &level(&[0, 0, 0]), Stack::Back), [2, 0, 1]);
    assert_eq!(restack(&flags(&[1, 2], 4), &level(&[0; 4]), Stack::Back), [1, 2, 0, 3]);
    // The band below: the third of bands 0, 0, 25000 sent back stays in front of the others.
    assert_eq!(restack(&flags(&[2], 3), &level(&[0, 0, 25_000]), Stack::Back), [0, 1, 2]);
    assert_eq!(restack(&flags(&[1], 3), &level(&[-5, 0, 25_000]), Stack::Back), [0, 1, 2]);
    assert_eq!(restack(&flags(&[0, 1], 3), &level(&[0, 0, 25_000]), Stack::Back), [0, 1, 2]);
}

#[test]
fn forward_and_backward_move_a_block_one_place_and_a_block_at_the_end_stays() {
    let flat = level(&[0; 5]);
    assert_eq!(restack(&flags(&[1, 2], 5), &flat, Stack::Forward), [0, 3, 1, 2, 4]);
    assert_eq!(restack(&flags(&[3, 4], 5), &flat, Stack::Forward), [0, 1, 2, 3, 4]);
    assert_eq!(restack(&flags(&[2, 4], 5), &flat, Stack::Forward), [0, 1, 3, 2, 4]);
    assert_eq!(restack(&flags(&[1, 2], 5), &flat, Stack::Backward), [1, 2, 0, 3, 4]);
    assert_eq!(restack(&flags(&[0, 1], 5), &flat, Stack::Backward), [0, 1, 2, 3, 4]);
    // The band is in the way.
    let bands = level(&[0, 0, 7]);
    assert_eq!(restack(&flags(&[1], 3), &bands, Stack::Forward), [0, 1, 2]);
    assert_eq!(restack(&flags(&[2], 3), &bands, Stack::Backward), [0, 1, 2]);
    assert_eq!(restack(&flags(&[0], 3), &bands, Stack::Forward), [1, 0, 2]);
}

#[test]
fn a_reorder_is_always_a_permutation() {
    // A deterministic spread of lists, picks and bands, in every direction.
    let mut seed = 0x2545_f491_4f6c_dd1d_u64;
    let mut next = move || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    for _ in 0..400 {
        let n = usize::try_from(next() % 12).unwrap();
        let selected: Vec<bool> = (0..n).map(|_| next() % 3 == 0).collect();
        let bands: Vec<Option<i64>> = (0..n).map(|_| if next() % 5 == 0 { None } else { Some(i64::try_from(next() % 3).unwrap() * 10) }).collect();
        for to in [Stack::Front, Stack::Back, Stack::Forward, Stack::Backward] {
            let order = restack(&selected, &bands, to);
            let mut sorted = order.clone();
            sorted.sort_unstable();
            assert_eq!(sorted, (0..n).collect::<Vec<_>>(), "{to:?} {selected:?} {bands:?}");
            // The ones not chosen keep the order they had among themselves.
            let rest: Vec<usize> = order.iter().copied().filter(|i| !selected[*i]).collect();
            assert!(rest.windows(2).all(|w| w[0] < w[1]), "{to:?} {selected:?} {bands:?} {order:?}");
        }
    }
}

#[test]
fn a_turn_and_a_mirror_are_what_they_say() {
    let p = turn_about((1.0, 1.0), FRAC_PI_2, (3.0, 1.0));
    assert!((p.0 - 1.0).abs() < 1e-12 && (p.1 - 3.0).abs() < 1e-12, "{p:?}");
    assert_eq!(mirror(FlipAxis::Horizontal, 2.0, (3.0, 5.0)), (1.0, 5.0));
    assert_eq!(mirror(FlipAxis::Vertical, 2.0, (3.0, 5.0)), (3.0, -1.0));
}
