//! Kani proofs of the lines on one axis ([`Marks`]), for every `f64`: their pitch is finite and above 0 and their origin finite, or there are none,
//! and any nearest line is finite. On lines an inch apart through 0 it is the number rounded, up to 10^12; from half an inch past that there is none.

use super::*;

/// [`Marks::new`], for **every** pitch, origin and scale: lines are made only from finite numbers with a pitch and a scale above 0, and then their pitch is finite and above
/// 0 and their origin finite, so a quotient that overflows or underflows to 0 makes none. Two-sided: at a scale of 1 every finite origin and pitch above 0 is kept as it is.
#[kani::proof]
fn lines_have_a_finite_pitch_above_zero_and_a_finite_origin_or_there_are_none() {
    let (pitch, origin, k): (f64, f64, f64) = (kani::any(), kani::any(), kani::any());
    let got = Marks::new(pitch, origin, k);
    let numbers = pitch.is_finite() && origin.is_finite() && k.is_finite() && pitch > 0.0 && k > 0.0;
    if !numbers {
        assert!(got.is_none());
    }
    if let Some(marks) = got {
        assert!(marks.pitch.is_finite() && marks.pitch > 0.0 && marks.origin.is_finite());
    }
    if numbers && k == 1.0 {
        assert!(got == Some(Marks { pitch, origin }));
    }
    kani::cover!(numbers & got.is_none() & (pitch > k), "a pitch that overflows at a small scale");
    kani::cover!(numbers & got.is_none() & (pitch < k), "a pitch that underflows to 0 at a large scale");
    kani::cover!(got.is_some() & (k != 1.0), "lines at a page scale");
}

/// [`Marks::nearest`], for **every** lines [`Marks::new`] can make (a finite pitch above 0, a finite origin) and every number: a line is given only for a finite number,
/// and it is finite.
#[kani::proof]
fn the_nearest_line_is_finite_and_only_of_a_finite_number() {
    let (pitch, origin, v): (f64, f64, f64) = (kani::any(), kani::any(), kani::any());
    kani::assume(pitch.is_finite() && pitch > 0.0 && origin.is_finite());
    let got = Marks { pitch, origin }.nearest(v);
    if !v.is_finite() {
        assert!(got.is_none());
    }
    if let Some(line) = got {
        assert!(line.is_finite());
    }
    kani::cover!(got.is_some() & (origin != 0.0), "a line of lines off the origin");
    kani::cover!(v.is_finite() & got.is_none(), "a number too many pitches away");
}

/// [`Marks::nearest`] of lines an inch apart through 0, for **every** number: the line is the number rounded to the nearest whole one (a half away from 0), within a half
/// of it, for every number within 10^12 of the origin; and none past that.
#[kani::proof]
fn on_lines_an_inch_apart_the_nearest_is_the_number_rounded() {
    let v: f64 = kani::any();
    let got = (Marks { pitch: 1.0, origin: 0.0 }).nearest(v);
    if v.is_finite() && v.abs() <= 1.0e12 {
        assert!(got == Some(v.round()));
        if let Some(line) = got {
            assert!((line - v).abs() <= 0.5);
        }
    }
    if v.abs() >= 1.0e12 + 0.5 {
        assert!(got.is_none());
    }
    kani::cover!(got == Some(-3.0), "a line below the origin");
    kani::cover!(got.is_some_and(|line| line != v), "a number between two lines");
}
