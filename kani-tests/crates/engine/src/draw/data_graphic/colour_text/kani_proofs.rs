//! Kani harnesses of the reading of a `visDGColorItem` text: a quoted text (`Cursor::quoted`) and a bound read as a
//! number ([`number`]). Each harness says its law; what is not proved is the last section of this file. By reading, `rgb_of` and `three` read a
//! leading `+` too (`RGB(+1,2,3)`), as `u8::from_str` does: harmless.
//!
//! Called: `Cursor::quoted(&mut self) -> Option<&str>` and the cursor's field, and `number(&str) -> bool`.

use super::{Cursor, number};

macro_rules! a_bound_is_a_number {
    ($name:ident, $read:ident, $number:literal) => {
        #[kani::proof]
        #[kani::stub(diacraft_calc::parse_decimal, $read)]
        fn $name() {
            assert_eq!(number(" 2.5 "), $number);
        }
    };
}

// [`number`]: with `diacraft_calc::parse_decimal` put out of the way by any finite `f64`, by NaN or an infinity, or by none, a bound is a number
// exactly in the first case. (One harness with a stub that kept what it gave in `static` atomics failed inside std's `atomic_load` under Kani, on no
// line of DiaCraft's: three stubs need no record.)
a_bound_is_a_number!(a_bound_read_as_a_finite_number_is_a_number, any_finite, true);
a_bound_is_a_number!(a_bound_read_as_nan_or_an_infinity_is_no_number, not_finite, false);
a_bound_is_a_number!(a_bound_read_as_no_number_is_no_number, no_number, false);

/// A text of quotes round a letter, an empty text, a comma and a letter after: `'x'`, `''` and `','` are quoted texts of it.
const QUOTES: &str = "'x'','y";

/// `Cursor::quoted`: for any part of a concrete text of quotes, letters and a comma, a quoted text is read exactly when the part starts with a quote
/// and holds another; it is what lies between the two, holds no quote, and the reading goes on right after the second (its length, the two quotes and
/// what is left are the part); else nothing is read.
#[kani::proof]
#[kani::unwind(10)]
fn a_quoted_text_is_what_lies_between_its_first_two_quotes() {
    let (from, to): (usize, usize) = (kani::any(), kani::any());
    kani::assume((from <= to) & (to <= QUOTES.len()));
    let Some(part) = QUOTES.get(from..to) else { return };
    let opens = part.starts_with('\'');
    let closes = part.get(1..).is_some_and(|inner| inner.contains('\''));
    let mut cursor = Cursor(part);
    match cursor.quoted() {
        Some(text) => {
            assert!(opens & closes);
            assert!(!text.contains('\''));
            assert!(part.get(1..1 + text.len()).is_some_and(|between| core::ptr::eq(between, text)));
            assert_eq!(part.as_bytes().get(1 + text.len()), Some(&b'\''));
            assert!(part.get(text.len() + 2..).is_some_and(|rest| core::ptr::eq(rest, cursor.0)));
            assert_eq!(text.len() + 2 + cursor.0.len(), part.len());
            kani::cover!(text.is_empty() & !cursor.0.is_empty(), "an empty text and more after it");
            kani::cover!(text == ",", "a comma between quotes");
        }
        None => {
            assert!(!(opens & closes));
            assert!(core::ptr::eq(cursor.0, part));
            kani::cover!(opens & !part.is_empty() & (part.len() > 1), "a quote never closed");
        }
    }
}

/// In place of `diacraft_calc::parse_decimal`: any finite number, whatever the text.
fn any_finite(_text: &str) -> Option<f64> {
    let n: f64 = kani::any();
    kani::assume(n.is_finite());
    Some(n)
}

/// In place of `diacraft_calc::parse_decimal`: NaN or an infinity, whatever the text.
fn not_finite(_text: &str) -> Option<f64> {
    let n: f64 = kani::any();
    kani::assume(!n.is_finite());
    Some(n)
}

/// In place of `diacraft_calc::parse_decimal`: no number.
fn no_number(_text: &str) -> Option<f64> {
    None
}

// --- Not proved here ---

// **Not proved here:** that [`rgb_of`] reads `RGB(d,e,f)` back as its numbers: ` RGB(d,e,f) ` with each letter in either case and three digits any
// ran CBMC out of memory, and with the letters as written past 600 s. That a number of three digits is read only up to 255 (`RGB(abc,7,0)` with all
// three digits any ran CBMC out of memory, and `RGB(2bc,7,0)` with two any ran past 600 s): by reading, `parse::<u8>` refuses a number above 255, and
// a unit test refuses a text holding `RGB(256,2,3)`. And that any text up to 24 bytes is read without a panic and only in the form (`rgb_of`,
// `three`, `colour_text`), and the parse of a whole text ([`parse`]): symbolic text through `to_ascii_lowercase`, `split` and `parse::<u8>` is a
// shape that runs past 600 s at four bytes; `parse` builds `Vec`s of `String`s. Every step is total (`get`, `strip_prefix`, `split`, `?`), so none
// panics by reading.
