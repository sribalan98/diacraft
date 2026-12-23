//! The length of the number a value starts with.

use super::number_length;

/// The length is inside the text, what it covers are the characters of a decimal number with at least one digit, and a digit is never left right behind it.
#[kani::proof]
#[kani::unwind(9)]
fn a_number_stays_inside_the_text_and_takes_every_digit() {
    let bytes: [u8; 7] = kani::any();
    let length = number_length(&bytes);
    assert!(length <= bytes.len());
    let (mut digits, mut marks, mut points, mut at) = (0_u32, 0_u32, 0_u32, 0_usize);
    while at < length {
        match bytes[at] {
            b'0'..=b'9' => digits += 1,
            b'.' => points += 1,
            b'e' | b'E' => marks += 1,
            b'+' | b'-' => {
                assert!(at == 0 || matches!(bytes[at - 1], b'e' | b'E'));
            }
            _ => panic!("no character of a number"),
        }
        at += 1;
    }
    assert!(points <= 1 && marks <= 1);
    if length > 0 {
        assert!(digits > marks, "a digit before the exponent and one in it");
        assert!(length == bytes.len() || !bytes[length].is_ascii_digit());
    }
    kani::cover!(length == 7 && marks == 1, "a number with an exponent");
    kani::cover!(length == 0, "no number");
    kani::cover!(length == 1, "a digit");
}
