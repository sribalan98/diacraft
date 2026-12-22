//! Kani proofs of the version reader of the update notice, beside it: which texts `version_of_bytes` takes for a version, and the three numbers it reads.
//!
//! The rule is stated from the **places** of the marks in a text (the first `-` or `+`, the dots before it), where the code reads the bytes one after another, so neither is a copy
//! of the other. The value of a run is held at the first number past a `u32`, since the code refuses every larger one alike.
//!
//! Proved by length, as a version holds at most 32 bytes: the whole rule up to 12 bytes; which texts are a version up to 16, for runs of at most nine digits; at 32 bytes, runs long
//! enough to pass a `u32`, every tail of `1.2.3`, and that no bytes make the code panic. **Not proved:** the whole rule for any text of 16 bytes, and the shape of a version for
//! any text of 32, each past 240 s with CaDiCaL and with Kissat; the unit tests of the parent module hold them.

use super::{MAX_VERSION_BYTES, version_of_bytes};

/// A version of 32 bytes with no tail, **any** digits in its runs, the dots at two given places: the runs' values where each fits a `u32`, zeros in front or not, and no version where
/// one is past it.
macro_rules! long_runs {
    ($($name:ident $first:literal $second:literal)*) => { $(
        #[kani::proof]
        #[kani::unwind(34)]
        fn $name() {
            let text: [u8; MAX_VERSION_BYTES] = laid_out($first, $second);
            let got = version_of_bytes(&text);
            assert!(is_the_rules(got, numbers(&text, $first, $second, MAX_VERSION_BYTES)));
            kani::cover!(got.is_some_and(|(a, b, c)| (a == u32::MAX) | (b == u32::MAX) | (c == u32::MAX)), "the largest number");
            kani::cover!(got.is_none(), "a run past the largest number");
        }
    )* };
}

long_runs! {
    a_first_run_of_twenty_eight_digits_is_its_value_or_no_version_past_a_u32 28 30
    a_second_run_of_twenty_eight_digits_is_its_value_or_no_version_past_a_u32 1 30
    a_third_run_of_twenty_eight_digits_is_its_value_or_no_version_past_a_u32 1 3
    three_runs_of_ten_digits_are_their_values_or_no_version_past_a_u32 10 21
}

/// `1.2.3` and a given mark, then **any** bytes, up to the most a version holds: a version exactly where each of them is an ASCII letter, a digit, a dot, `-` or `+`, and its numbers
/// stay 1, 2 and 3 whatever the tail holds.
macro_rules! tails {
    ($($name:ident $mark:literal)*) => { $(
        #[kani::proof]
        #[kani::unwind(34)]
        fn $name() {
            let mut bytes: [u8; MAX_VERSION_BYTES] = kani::any();
            for (b, c) in bytes.iter_mut().zip([b'1', b'.', b'2', b'.', b'3', $mark]) {
                *b = c;
            }
            let length = any_length(MAX_VERSION_BYTES);
            kani::assume(length >= 6);
            let text = &bytes[..length];
            let mut plain = true;
            for b in text {
                plain &= is_tail_byte(*b);
            }
            let got = version_of_bytes(text);
            assert!(got.is_some() == plain);
            if let Some(numbers) = got {
                assert!(numbers == (1, 2, 3));
            }
            kani::cover!(plain & (length == 6), "a mark alone");
            kani::cover!(plain & (length == MAX_VERSION_BYTES), "the longest tail");
            kani::cover!(!plain & (length == MAX_VERSION_BYTES), "a byte no tail holds");
        }
    )* };
}

tails! {
    a_tail_after_a_minus_is_letters_digits_dots_and_marks_and_changes_no_number b'-'
    a_tail_after_a_plus_is_letters_digits_dots_and_marks_and_changes_no_number b'+'
}

/// The first number past a `u32`, at which [`value`] holds every larger one.
const PAST: u64 = u32::MAX as u64 + 1;

/// Where the parts of a text stand: the first two dots before the tail, and the tail's mark (the text's length for what is not there).
struct Places {
    first: usize,
    second: usize,
    tail: usize,
    /// How many dots stand before the tail.
    dots: usize,
    /// Every byte before the tail is a digit or a dot, and every byte of the tail an ASCII letter, a digit, a dot, `-` or `+`.
    plain: bool,
}

impl Places {
    fn of(text: &[u8]) -> Places {
        let mut places = Places { first: text.len(), second: text.len(), tail: text.len(), dots: 0, plain: true };
        for i in (0..text.len()).rev() {
            if (text[i] == b'-') | (text[i] == b'+') {
                places.tail = i;
            }
        }
        for (i, b) in text.iter().enumerate() {
            let dot = *b == b'.';
            if i >= places.tail {
                places.plain &= is_tail_byte(*b);
            } else if dot {
                if places.dots == 0 {
                    places.first = i;
                }
                if places.dots == 1 {
                    places.second = i;
                }
                places.dots += 1;
            } else {
                places.plain &= b.is_ascii_digit();
            }
        }
        places
    }

    /// Three runs of at least one digit joined by two dots, then nothing or a tail.
    fn have_a_versions_shape(&self) -> bool {
        self.plain && self.dots == 2 && self.first > 0 && self.second > self.first + 1 && self.tail > self.second + 1
    }
}

/// The number the digits from `from` up to `to` write, or [`PAST`] for any larger than a `u32`.
fn value(text: &[u8], from: usize, to: usize) -> u64 {
    let mut value = 0_u64;
    for (i, b) in text.iter().enumerate() {
        if (i >= from) & (i < to) {
            value = (value * 10 + u64::from(b.wrapping_sub(b'0'))).min(PAST);
        }
    }
    value
}

/// What the rule makes of a text: its three numbers, where it has a version's shape and each fits a `u32`.
fn rule(text: &[u8]) -> Option<(u64, u64, u64)> {
    let places = Places::of(text);
    if !places.have_a_versions_shape() {
        return None;
    }
    numbers(text, places.first, places.second, places.tail)
}

/// The numbers of the three runs that two dots and an end bound, where each fits a `u32`.
fn numbers(text: &[u8], first: usize, second: usize, end: usize) -> Option<(u64, u64, u64)> {
    let (major, minor, patch) = (value(text, 0, first), value(text, first + 1, second), value(text, second + 1, end));
    ((major < PAST) & (minor < PAST) & (patch < PAST)).then_some((major, minor, patch))
}

/// The answer of the code is the rule's.
fn is_the_rules(got: Option<(u32, u32, u32)>, rule: Option<(u64, u64, u64)>) -> bool {
    match (got, rule) {
        (Some(got), Some(rule)) => (u64::from(got.0) == rule.0) & (u64::from(got.1) == rule.1) & (u64::from(got.2) == rule.2),
        (None, None) => true,
        _ => false,
    }
}

/// The bytes of a version's tail: ASCII letters, digits, dots and the two marks.
fn is_tail_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() | (b == b'.') | (b == b'-') | (b == b'+')
}

/// Any length up to `most`.
fn any_length(most: usize) -> usize {
    let length: usize = kani::any();
    kani::assume(length <= most);
    length
}

/// `version_of_bytes`, for **every** text of up to 12 bytes, whatever they are: a version exactly where the text is three runs of digits joined by dots, then nothing or a tail, and
/// each run fits a `u32`; its numbers are the values of the runs.
#[kani::proof]
#[kani::unwind(14)]
fn a_text_of_up_to_twelve_bytes_is_a_version_exactly_by_the_rule_and_its_numbers_are_its_runs() {
    let bytes: [u8; 12] = kani::any();
    let text = &bytes[..any_length(12)];
    let got = version_of_bytes(text);
    assert!(is_the_rules(got, rule(text)));
    kani::cover!(got.is_some() & (text.len() == 5), "the shortest version");
    kani::cover!(got.is_some() & (text.len() == 12), "a version of twelve bytes");
    kani::cover!(got.is_none() & (text.len() == 12), "no version of twelve bytes");
    kani::cover!(got.is_none() & text.is_empty(), "no text");
}

/// For **every** text of up to 16 bytes: what is read as a version has a version's shape.
#[kani::proof]
#[kani::unwind(18)]
fn a_version_of_up_to_sixteen_bytes_is_three_runs_of_digits_and_a_tail() {
    let bytes: [u8; 16] = kani::any();
    let text = &bytes[..any_length(16)];
    let got = version_of_bytes(text);
    let places = Places::of(text);
    if got.is_some() {
        assert!(places.have_a_versions_shape());
    }
    kani::cover!(got.is_some() & (text.len() == 16), "a version of sixteen bytes");
    kani::cover!(got.is_none() & (places.dots == 16), "dots and nothing else");
}

/// For **every** text of up to 16 bytes with a version's shape and runs of at most nine digits, which always fit a `u32`: it is read as a version.
#[kani::proof]
#[kani::unwind(18)]
fn three_runs_of_up_to_nine_digits_and_a_tail_are_a_version_up_to_sixteen_bytes() {
    let bytes: [u8; 16] = kani::any();
    let text = &bytes[..any_length(16)];
    let places = Places::of(text);
    kani::assume(places.have_a_versions_shape());
    kani::assume((places.first <= 9) & (places.second - places.first <= 10) & (places.tail - places.second <= 10));
    assert!(version_of_bytes(text).is_some());
    kani::cover!((text.len() == 16) & (places.tail == 16), "sixteen bytes with no tail");
    kani::cover!((text.len() == 16) & (places.tail < 16), "sixteen bytes with a tail");
}

/// Every text of `N` bytes that is three runs of digits with the dots at two given places, the digits any.
fn laid_out<const N: usize>(first: usize, second: usize) -> [u8; N] {
    let mut text: [u8; N] = kani::any();
    for (i, b) in text.iter_mut().enumerate() {
        if i == first || i == second {
            *b = b'.';
        } else {
            kani::assume(b.is_ascii_digit());
        }
    }
    text
}

/// **Any** 32 bytes, the most the code reads: no step of it overflows, panics or is out of a list. A shorter text is the start of one of them, read by the same steps.
#[kani::proof]
#[kani::unwind(34)]
fn no_bytes_make_the_version_reader_panic() {
    let bytes: [u8; MAX_VERSION_BYTES] = kani::any();
    let got = version_of_bytes(&bytes);
    kani::cover!(got.is_some(), "the longest version");
}

/// A text of more than 32 bytes, up to 64, is no version, whatever it holds.
#[kani::proof]
#[kani::unwind(2)]
fn a_text_of_more_than_thirty_two_bytes_is_no_version() {
    let bytes: [u8; 2 * MAX_VERSION_BYTES] = kani::any();
    let length = any_length(2 * MAX_VERSION_BYTES);
    kani::assume(length > MAX_VERSION_BYTES);
    assert!(version_of_bytes(&bytes[..length]).is_none());
    kani::cover!(length == MAX_VERSION_BYTES + 1, "a byte more");
}
