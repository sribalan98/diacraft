//! The share a Data Bar or a Progress Bar fills, `share_of`.
use super::share_of;

/// Nothing at or below the minimum and the whole at or above the maximum, on one range at a time, the value any number. (The law for every three numbers ran past
/// 600 s: three symbolic numbers through a division.) The ranges are the unit test's 15 to 150 and one of large ends.
macro_rules! ends_of {
    ($name:ident, $min:expr, $max:expr) => {
        /// `share_of` for **every** value against one range: nothing at or below its minimum, the whole at or above its maximum, and a share from 0 to 1 between.
        #[kani::proof]
        fn $name() {
            let value: f64 = kani::any();
            let (min, max): (f64, f64) = ($min, $max);
            let share = share_of(value, min, max);
            assert_eq!(share.is_none(), !value.is_finite());
            if let Some(s) = share {
                assert!((0.0..=1.0).contains(&s));
                if value <= min {
                    assert!(s == 0.0);
                }
                if value >= max {
                    assert!(s == 1.0);
                }
            }
            kani::cover!(share.is_some_and(|s| (s > 0.0) & (s < 1.0)), "a share inside");
            kani::cover!(value == f64::MAX, "the largest value");
        }
    };
}

ends_of!(a_share_of_the_range_15_to_150_is_0_below_and_1_above, 15.0, 150.0);
ends_of!(a_share_of_a_range_of_large_ends_is_0_below_and_1_above, -1.0e300, 1.0e300);

/// Whether three numbers make no range: one of them is not finite, the maximum is not above the minimum, or the span between them is too large for a number.
fn no_range(value: f64, min: f64, max: f64) -> bool {
    !value.is_finite() || !min.is_finite() || !max.is_finite() || max <= min || !(max - min).is_finite()
}

/// `share_of` for **every** three numbers, NaN and both infinities included: no share exactly when they make no range.
#[kani::proof]
fn a_share_is_none_exactly_where_there_is_no_range() {
    let (value, min, max): (f64, f64, f64) = (kani::any(), kani::any(), kani::any());
    assert_eq!(share_of(value, min, max).is_none(), no_range(value, min, max));
    // The span is worked out only between two finite ends (`inf - inf` would be a NaN, which Kani refuses).
    let too_wide = max.is_finite() && min.is_finite() && max > min && (max - min).is_infinite();
    kani::cover!(value.is_nan(), "a value that is no number");
    kani::cover!(max == min, "a range of one number");
    kani::cover!(too_wide, "a span too large for a number");
    kani::cover!(!no_range(value, min, max), "a range");
}

/// `share_of` for **every** three numbers: a share is a number from 0 to 1, never NaN, however far outside the range the value is.
#[kani::proof]
fn a_share_is_a_number_from_0_to_1() {
    let (value, min, max): (f64, f64, f64) = (kani::any(), kani::any(), kani::any());
    if let Some(share) = share_of(value, min, max) {
        assert!((0.0..=1.0).contains(&share));
    }
    kani::cover!(share_of(value, min, max).is_some_and(|s| (s > 0.0) & (s < 1.0)), "a share inside");
}
