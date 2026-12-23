//! How a table's number formats are read on short inputs: the end of a quoted or bracketed run, and whether a format
//! shows a date.
//!
//! **Not proved here** (the unit tests hold them): format codes past six ASCII characters; the ISO forms a text file writes (`iso_date`), whose harnesses ran
//! out of memory or past 900 s even with two free digits and the rest of the text fixed, and even with jiff's `DateTime::new` replaced by any answer; and a workbook's
//! serial number (`serial_date`), whose sum of seconds in jiff ran past 600 s on a free number.
use super::*;

macro_rules! date_code_harnesses {
    ($($name:ident: $n:literal),* $(,)?) => {
        $(
            /// `code_is_date` for **every** ASCII number format of this many characters: it ends, and never panics; a format with no `y`, `d` or `m` shows no date; one
            /// that starts with `y` or `d`, or with three `m`s, shows one; and one that is all quoted text shows none.
            #[kani::proof]
            #[kani::unwind(9)]
            fn $name() {
                let bytes: [u8; $n] = kani::any();
                kani::assume(bytes.is_ascii());
                let Ok(code) = String::from_utf8(bytes.to_vec()) else { return };
                let date = code_is_date(&code);
                let has = |letter: u8| bytes.iter().any(|b| b.to_ascii_lowercase() == letter);
                if !has(b'y') && !has(b'd') && !has(b'm') {
                    assert!(!date);
                }
                let first = bytes[0].to_ascii_lowercase();
                if first == b'y' || first == b'd' {
                    assert!(date);
                }
                if bytes[..3].iter().all(|b| b.to_ascii_lowercase() == b'm') {
                    assert!(date);
                }
                if bytes[0] == b'"' && bytes[$n - 1] == b'"' && !(1..$n - 1).any(|i| bytes[i] == b'"') {
                    assert!(!date);
                }
                kani::cover!(date & !has(b'y') & !has(b'd'), "a month and nothing else");
                kani::cover!(!date & has(b'm'), "an m that is a minute");
                kani::cover!(!date & has(b'y'), "a y in quotes or brackets");
            }
        )*
    };
}

date_code_harnesses! {
    a_number_format_of_five_characters_shows_a_date_by_its_y_d_and_month_m: 5,
    a_number_format_of_six_characters_shows_a_date_by_its_y_d_and_month_m: 6,
}

/// `closing` for **every** run of up to eight bytes and every end byte: the length up to and including the first `end` after the first byte, or the whole run; so a step
/// of `code_is_date` is never 0 on a run that holds anything, and never passes its end.
#[kani::proof]
#[kani::unwind(10)]
fn a_quoted_or_bracketed_run_ends_at_its_first_closing_byte_after_the_first_or_at_the_end() {
    let bytes: [u8; 8] = kani::any();
    let len: usize = kani::any();
    kani::assume(len <= 8);
    let end: u8 = kani::any();
    let rest = &bytes[..len];
    let n = closing(rest, end);
    if len == 0 {
        assert!(n == 0);
        return;
    }
    assert!(1 <= n && n <= len);
    match (1..len).find(|&i| rest[i] == end) {
        Some(i) => {
            assert!(n == i + 1 && rest[n - 1] == end);
        }
        None => {
            assert!(n == len);
        }
    }
    // `&` reads both sides, so the covers read `bytes`, which is never shorter than eight.
    kani::cover!((len == 8) & (n == 2), "closed by the second byte");
    kani::cover!((len == 8) & (n == 8) & (bytes[7] != end), "never closed");
    kani::cover!((len > 1) & (bytes[0] == end) & (n == len), "the first byte is not the closing one");
}
