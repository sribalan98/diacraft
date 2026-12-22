//! Kani proofs of the whole numbers a theme part states ([`plain`], [`signed`], [`opt_plain`]): digits and nothing else, so a
//! value the schema holds to zero or more is not read with a sign.

use super::*;

/// [`opt_plain`] of an attribute with the text `$text`: `$want`, and no panic. One harness a text.
macro_rules! an_attribute_reads_as {
    ($($name:ident: $text:literal => $want:expr),* $(,)?) => {
        $(
            #[kani::proof]
            #[kani::unwind(24)]
            fn $name() {
                let el = with_rad($text);
                assert!(opt_plain(&el, "rad") == $want);
                assert!(opt_plain(&el, "dir") == Some(None));
                std::mem::forget(el);
            }
        )*
    };
}

an_attribute_reads_as! {
    an_attribute_of_digits_is_its_number: "63500" => Some(Some(63_500)),
    an_attribute_with_a_minus_is_not_read: "-63500" => None,
    an_attribute_with_a_plus_is_not_read: "+63500" => None,
    an_attribute_of_minus_0_is_not_read: "-0" => None,
    an_empty_attribute_is_not_read: "" => None,
    an_attribute_of_eighteen_nines_is_its_number: "999999999999999999" => Some(Some(999_999_999_999_999_999)),
    an_attribute_of_nineteen_digits_is_not_read: "9223372036854775807" => None,
}

/// A byte of a number's text by its kind: a digit, a plus, a minus, a space or a letter.
fn byte(kind: u8, digit: u8) -> u8 {
    match kind % 5 {
        0 => b'0' + digit % 10,
        1 => b'+',
        2 => b'-',
        3 => b' ',
        _ => b'x',
    }
}

/// [`plain`] for **every** text of three bytes by their kinds: their value exactly when all three are digits, and no number otherwise; and no number for
/// no text. [`signed`] reads the same texts, and a minus before two digits as the negative of their value.
#[kani::proof]
#[kani::unwind(8)]
fn a_plain_number_is_digits_and_nothing_else() {
    assert!(plain("").is_none());
    let (kinds, digits): ([u8; 3], [u8; 3]) = (kani::any(), kani::any());
    let bytes = [byte(kinds[0], digits[0]), byte(kinds[1], digits[1]), byte(kinds[2], digits[2])];
    let text = std::str::from_utf8(&bytes).unwrap_or("");
    let value = |from: usize| bytes[from..].iter().fold(0i64, |n, b| n * 10 + i64::from(b.wrapping_sub(b'0')));
    let are_digits = |from: usize| bytes[from..].iter().all(u8::is_ascii_digit);
    let got = plain(text);
    assert!(got == are_digits(0).then(|| value(0)));
    let with_sign = signed(text);
    if (bytes[0] == b'-') & are_digits(1) {
        assert!(with_sign == Some(-value(1)));
    } else {
        assert!(with_sign == got);
    }
    kani::cover!(got == Some(999), "the largest of three digits");
    kani::cover!(got == Some(7), "a number from a 0");
    kani::cover!((bytes[0] == b'+') & are_digits(1), "a plus before digits");
    kani::cover!(with_sign == Some(-10), "minus ten");
    kani::cover!((with_sign == Some(0)) & got.is_none(), "minus 0 is 0 where a sign is read");
}

/// An element with one attribute, `rad`.
fn with_rad(text: &str) -> El {
    El { name: String::new(), attrs: vec![("rad".to_owned(), text.to_owned())], children: Vec::new() }
}
