//! Kani harnesses for the test of a geometry the reader stops at before its glue points ([`reads_no_glue_points`]).

use std::ascii;
use std::sync::atomic::{AtomicU64, Ordering};

use super::*;

/// [`reads_no_glue_points`] of a view box of four texts that say **every** four finite numbers, and a text path that is not `true`: the reader stops exactly when the width or the height is 0 or
/// less. `$text` is the view box, with the separators under proof, and `$path` the text path.
macro_rules! a_view_box_stops_the_reader_exactly_when_it_has_no_width_or_height {
    ($($name:ident: $path:expr, $text:literal),* $(,)?) => {
        $(
            #[kani::proof]
            #[kani::stub(crate::read::values::units::number_any, number_said)]
            #[kani::unwind(12)]
            fn $name() {
                let [_, _, width, height] = any_numbers();
                let got = reads_no_glue_points($path, Some($text));
                assert!(got == (width <= 0.0 || height <= 0.0));
                kani::cover!((width < 0.0) & (height > 0.0), "a negative width");
                kani::cover!((width > 0.0) & (height == 0.0), "a height of 0");
                kani::cover!(!got, "a whole view box");
            }
        )*
    };
}

a_view_box_stops_the_reader_exactly_when_it_has_no_width_or_height! {
    a_view_box_between_blanks_stops_the_reader_exactly_when_it_has_no_width_or_height: None, "0 1 2 3",
    a_view_box_between_commas_stops_the_reader_exactly_when_it_has_no_width_or_height: None, "0,1, 2\t3",
    a_view_box_beside_a_text_path_of_false_stops_the_reader_exactly_when_it_has_no_width_or_height: Some("false"), "0 1 2 3",
}

/// [`reads_no_glue_points`] of a view box `$text`, whatever numbers it says: one that has not four, or has a text that is no number (`9` here), is read as the default, and the reader goes on to the
/// glue points.
macro_rules! a_view_box_that_does_not_read_never_stops_the_reader {
    ($($name:ident: $text:literal),* $(,)?) => {
        $(
            #[kani::proof]
            #[kani::stub(crate::read::values::units::number_any, number_said)]
            #[kani::unwind(12)]
            fn $name() {
                let [left, top, width, height] = any_numbers();
                assert!(!reads_no_glue_points(None, Some($text)));
                kani::cover!((left < 0.0) & (top < 0.0) & (width < 0.0) & (height < 0.0), "negative numbers alone");
            }
        )*
    };
}

a_view_box_that_does_not_read_never_stops_the_reader! {
    a_view_box_of_no_number_never_stops_the_reader: " ,",
    a_view_box_of_three_numbers_never_stops_the_reader: "0 2 3",
    a_view_box_of_five_numbers_never_stops_the_reader: "0 1 2 3 3",
    a_view_box_whose_left_is_no_number_never_stops_the_reader: "9 1 2 3",
    a_view_box_whose_top_is_no_number_never_stops_the_reader: "0 9 2 3",
    a_view_box_whose_width_is_no_number_never_stops_the_reader: "0 1 9 3",
    a_view_box_whose_height_is_no_number_never_stops_the_reader: "0 1 2 9",
}

/// The numbers the view box under proof says, as bits: [`any_numbers`] writes them and [`number_said`] reads them.
static SAID: [AtomicU64; 4] = [AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0)];

/// [`reads_no_glue_points`] with no view box, for **every** text of up to five ASCII characters as `draw:text-path`, or none: the reader stops exactly for the word `true`.
#[kani::proof]
#[kani::unwind(7)]
fn a_text_path_stops_the_reader_exactly_when_it_is_the_word_true() {
    let bytes: [u8; 5] = kani::any();
    let Some(blank) = ascii::Char::from_u8(b' ') else { return };
    let mut raw = [blank; 5];
    for (to, from) in raw.iter_mut().zip(bytes) {
        kani::assume(from < 128);
        *to = ascii::Char::from_u8(from).unwrap_or(blank);
    }
    let len: usize = kani::any();
    kani::assume(len <= 5);
    let word = raw.get(..len).unwrap_or(&[]).as_str();
    let given: bool = kani::any();
    let [a, b, c, d, _] = bytes;
    let is_true = len == 4 && a == b't' && b == b'r' && c == b'u' && d == b'e';
    assert!(reads_no_glue_points(given.then_some(word), None) == (given && is_true));
    kani::cover!(given & is_true, "a fontwork");
    kani::cover!(given & (len == 5) & (a == b'f'), "a word that starts as false does");
    kani::cover!(given & (len == 0), "an empty value");
}

/// Four of any finite numbers, put in [`SAID`].
fn any_numbers() -> [f64; 4] {
    let mut out = [0.0; 4];
    for (slot, to) in SAID.iter().zip(out.iter_mut()) {
        let n: f64 = kani::any();
        kani::assume(n.is_finite());
        slot.store(n.to_bits(), Ordering::Relaxed);
        *to = n;
    }
    out
}

/// In place of `units::number_any`, which gives a finite number or none: the number in the slot the text's digit names, and none for a digit past the last slot, so that a concrete text says any
/// numbers.
#[expect(dead_code, reason = "the stub's stand-in for `units::number_any`: only `kani::stub` names it")]
fn number_said(text: &str) -> Option<f64> {
    let slot = text.as_bytes().first().and_then(|b| b.checked_sub(b'0')).and_then(|n| SAID.get(usize::from(n)))?;
    Some(f64::from_bits(slot.load(Ordering::Relaxed)))
}

/// [`reads_no_glue_points`] of a fontwork, for **every** four finite numbers as its view box: the reader stops, whatever the box is.
#[kani::proof]
#[kani::stub(crate::read::values::units::number_any, number_said)]
#[kani::unwind(12)]
fn a_fontwork_stops_the_reader_whatever_its_view_box_is() {
    let [_, _, width, height] = any_numbers();
    assert!(reads_no_glue_points(Some("true"), Some("0 1 2 3")));
    kani::cover!((width > 0.0) & (height > 0.0), "a whole view box");
}
