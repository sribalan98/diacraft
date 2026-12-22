//! Kani harnesses for the test of a group's frame against the box of its members ([`is_members_box`]).

use std::sync::atomic::{AtomicU64, Ordering};

use super::*;

/// A frame of 2 by 1 inches and its box with one number, `$at` in the frame, set to **every** number in turn, NaN and the infinities too: it is the members' box exactly when that number is within a
/// millionth of an inch of `$at`. `$n` is the place of the number among `w`, `h`, `x0`, `y0`, `x1`, `y1`.
macro_rules! one_number_off {
    ($($name:ident: $n:literal, $at:literal),* $(,)?) => {
        $(
            #[kani::proof]
            fn $name() {
                let v: f64 = kani::any();
                let mut all = [2.0, 1.0, 0.0, 0.0, 2.0, 1.0];
                all[$n] = v;
                let [w, h, x0, y0, x1, y1] = all;
                let got = is_members_box((w, h), (x0, y0, x1, y1));
                assert!(got == ((v - $at).abs() <= FRAME_TOLERANCE));
                kani::cover!(got & (v != $at), "a hair off");
                kani::cover!(!got & (v > $at) & (v < $at + 0.00001), "just past the tolerance");
                kani::cover!(v.is_infinite(), "a number at infinity");
            }
        )*
    };
}

one_number_off! {
    a_frame_is_the_members_box_exactly_when_its_width_is_the_boxes: 0, 2.0,
    a_frame_is_the_members_box_exactly_when_its_height_is_the_boxes: 1, 1.0,
    a_box_is_the_frames_exactly_when_its_left_is_at_the_origin: 2, 0.0,
    a_box_is_the_frames_exactly_when_its_bottom_is_at_the_origin: 3, 0.0,
    a_box_is_the_frames_exactly_when_its_right_is_at_the_width: 4, 2.0,
    a_box_is_the_frames_exactly_when_its_top_is_at_the_height: 5, 1.0,
}

/// The largest length and the tolerance under proof, as bits: the harness writes them and [`tolerance_given`] reads them.
static LARGEST: AtomicU64 = AtomicU64::new(0);
static GIVEN: AtomicU64 = AtomicU64::new(0);

/// [`is_members_box`], for **every** six numbers: a frame or a box with a number that is NaN or an infinity is never the members' box. (Left out: two opposite sides at one infinity, whose difference
/// is no number, which stops Kani's own check.)
#[kani::proof]
fn a_frame_or_a_box_with_a_number_that_is_not_finite_is_never_the_members_box() {
    let (w, h, x0, y0, x1, y1): (f64, f64, f64, f64, f64, f64) = (kani::any(), kani::any(), kani::any(), kani::any(), kani::any(), kani::any());
    kani::assume(!(x0.is_infinite() && x0 == x1) && !(y0.is_infinite() && y0 == y1));
    let got = is_members_box((w, h), (x0, y0, x1, y1));
    if !(w.is_finite() && h.is_finite() && x0.is_finite() && y0.is_finite() && x1.is_finite() && y1.is_finite()) {
        assert!(!got);
    }
    kani::cover!(got, "a box");
    kani::cover!(y1.is_nan(), "a top that is no number");
    kani::cover!(x0.is_infinite() & x1.is_infinite(), "a box with no left and no right end");
}

/// In place of [`tolerance`], whose product the solver does not compare with a second one in its time: the tolerance the harness chose. It is asked for at the largest length the frame or the box has,
/// which is finite.
#[expect(dead_code, reason = "the stub's stand-in for `tolerance`: only `kani::stub` names it")]
fn tolerance_given(scale: f64) -> f64 {
    assert!(scale.is_finite() && scale == f64::from_bits(LARGEST.load(Ordering::Relaxed)));
    f64::from_bits(GIVEN.load(Ordering::Relaxed))
}

/// [`is_members_box`], for **every** six finite numbers and whatever [`tolerance`] gives for the largest length the frame or the box has: the box is the frame's exactly when that length is finite
/// and each side of the box is within the tolerance of the frame's.
#[kani::proof]
#[kani::stub(crate::write::elements::groups::tolerance, tolerance_given)]
fn a_box_is_the_frames_exactly_when_each_side_is_within_the_tolerance() {
    let (w, h, x0, y0, x1, y1): (f64, f64, f64, f64, f64, f64) = (kani::any(), kani::any(), kani::any(), kani::any(), kani::any(), kani::any());
    kani::assume(w.is_finite() && h.is_finite() && x0.is_finite() && y0.is_finite() && x1.is_finite() && y1.is_finite());
    let most: f64 = kani::any();
    kani::assume(most >= 0.0);
    let largest = w.abs().max(h.abs()).max((x1 - x0).abs()).max((y1 - y0).abs());
    LARGEST.store(largest.to_bits(), Ordering::Relaxed);
    GIVEN.store(most.to_bits(), Ordering::Relaxed);
    let got = is_members_box((w, h), (x0, y0, x1, y1));
    let near = x0.abs() <= most && y0.abs() <= most && (x1 - w).abs() <= most && (y1 - h).abs() <= most;
    assert!(got == (largest.is_finite() && near));
    kani::cover!(got & (x0 != 0.0) & (y1 != h), "a box a hair off");
    kani::cover!(near & !largest.is_finite(), "a box longer than the largest number");
}

/// [`tolerance`], for **every** length, NaN and the infinities too: a millionth of an inch exactly up to 999 inches and never less, finite for a finite length, and less than the length from an inch
/// on.
#[kani::proof]
fn the_tolerance_of_a_finite_length_is_finite_and_a_small_part_of_it() {
    let scale: f64 = kani::any();
    let got = tolerance(scale);
    assert!(got >= FRAME_TOLERANCE);
    if scale.is_nan() || scale <= 999.0 {
        assert!(got == FRAME_TOLERANCE);
    }
    if scale.is_finite() {
        assert!(got.is_finite());
        assert!(scale < 1.0 || got < scale);
    }
    kani::cover!(scale.is_finite() & (got > FRAME_TOLERANCE), "a tolerance that grew with the length");
    kani::cover!(scale.is_nan(), "a length that is no number");
}

/// A frame of **every** finite size is the box that runs from its origin to that size.
#[kani::proof]
fn a_frame_is_the_box_from_its_origin_to_its_size() {
    let (w, h): (f64, f64) = (kani::any(), kani::any());
    kani::assume(w.is_finite() && h.is_finite());
    assert!(is_members_box((w, h), (0.0, 0.0, w, h)));
    kani::cover!((w > 0.0) & (h == 0.0), "a frame with no height");
}

/// The tolerance grows with the size: the box of a frame 5,000 inches wide may have its left side a billionth of that (five millionths of an inch) off the origin, and not a tenth more, for **every**
/// place of that side that is a number, an infinity too.
#[kani::proof]
fn a_wide_frames_box_may_be_a_billionth_of_the_width_off() {
    let x0: f64 = kani::any();
    kani::assume(!x0.is_nan());
    let got = is_members_box((5000.0, 1.0), (x0, 0.0, 5000.0, 1.0));
    if x0.abs() <= 4.9e-6 {
        assert!(got);
    }
    if x0.abs() >= 5.5e-6 {
        assert!(!got);
    }
    kani::cover!(got & (x0 > FRAME_TOLERANCE), "off by more than a small frame's tolerance");
}

/// [`is_members_box`] with the box's left side at **every** number, an infinity too: the box is the frame's only when that side is within a millionth of an inch of the origin.
#[kani::proof]
fn a_box_with_its_left_side_at_infinity_is_never_the_frames() {
    let x0: f64 = kani::any();
    kani::assume(!x0.is_nan());
    if is_members_box((2.0, 1.0), (x0, 0.0, 2.0, 1.0)) {
        assert!(x0.abs() <= FRAME_TOLERANCE);
    }
}

/// [`is_members_box`] with the box's left and right sides at **every** two finite numbers: the box of a frame 2 inches wide starts within an inch of the origin.
#[kani::proof]
fn a_box_wider_than_the_largest_number_is_never_the_frames() {
    let (x0, x1): (f64, f64) = (kani::any(), kani::any());
    kani::assume(x0.is_finite() && x1.is_finite());
    if is_members_box((2.0, 1.0), (x0, 0.0, x1, 1.0)) {
        assert!(x0.abs() <= 1.0);
    }
}
