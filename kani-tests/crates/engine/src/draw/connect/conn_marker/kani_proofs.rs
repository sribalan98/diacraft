//! Kani proof that a number in a connection point marker is read exactly up to `u32::MAX`, and told from one past it and from text that is no number
//! ([`canonical_number`]). The text is ten characters: `429496729`, then any ASCII one.

use super::{Num, canonical_number};

/// The shared numeric token of a marker's row and generation, at the u32 boundary.
/// The last ASCII byte can be any digit or any other ASCII character.
#[kani::proof]
#[kani::unwind(12)]
fn connection_point_marker_number_separates_overflow_from_bad_syntax() {
    let mut digits = *b"4294967290";
    let last: u8 = kani::any();
    kani::assume(last.is_ascii());
    digits[9] = last;
    let text = std::str::from_utf8(&digits).unwrap();
    let parsed = canonical_number(&text[..10]);
    match parsed {
        Some(Num::Fits(n)) => {
            assert!((b'0'..=b'5').contains(&last));
            assert_eq!(u64::from(n), 4_294_967_290 + u64::from(last - b'0'));
        }
        Some(Num::Past) => {
            assert!((b'6'..=b'9').contains(&last));
        }
        None => {
            assert!(!last.is_ascii_digit());
        }
    }
    kani::cover!(last == b'5', "last representable number");
    kani::cover!(last == b'6', "first unrepresentable number");
    kani::cover!(last == b':', "non-digit after nine digits");
}
