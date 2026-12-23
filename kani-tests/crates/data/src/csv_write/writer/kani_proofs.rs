//! Kani proof of what the CSV writer takes for a plain number (`is_plain_number`), for **every** text of six bytes: it holds one digit or
//! more, at most one point, signs only at its start or after the `e` of an exponent, and nothing else. `csv_write/kani_proofs.rs` proves the guard
//! that asks it (`would_run`).

use super::*;

/// `is_plain_number` for **every** text of six bytes: never a panic, and a plain number holds a digit and nothing but digits, signs, a point and `e` or `E`, with a
/// sign only first or after the `e`.
#[kani::proof]
#[kani::unwind(9)]
fn a_plain_number_is_digits_with_a_sign_a_point_and_an_exponent_at_most() {
    let bytes: [u8; 6] = kani::any();
    let Ok(text) = String::from_utf8(bytes.to_vec()) else { return };
    if is_plain_number(&text) {
        assert!(bytes.iter().any(u8::is_ascii_digit));
        assert!(bytes.iter().all(|b| b.is_ascii_digit() || matches!(b, b'+' | b'-' | b'.' | b'e' | b'E')));
        assert!(bytes.iter().filter(|&&b| b == b'.').count() <= 1);
        assert!((1..bytes.len()).all(|i| !matches!(bytes[i], b'+' | b'-') || matches!(bytes[i - 1], b'e' | b'E')));
        kani::cover!(bytes.contains(&b'e'), "an exponent");
    }
    kani::cover!(!is_plain_number(&text) & bytes.iter().all(|b| b.is_ascii_digit() || *b == b'.'), "two points");
}
