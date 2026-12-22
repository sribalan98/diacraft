//! Kani proof of the zoom a link's `ExtraInfo` asks for (`zoom_of`), for **every** ASCII text of eight characters: one is read only after `zoom=` in
//! lower case, with digits alone after it.

use super::*;

/// `zoom_of` for **every** ASCII text of eight characters: a zoom only when the text starts with `zoom=` exactly (in lower case) and goes on with digits.
#[kani::proof]
#[kani::unwind(12)]
fn a_zoom_is_read_only_after_its_exact_key() {
    let bytes: [u8; 8] = kani::any();
    kani::assume(bytes.is_ascii());
    let Ok(text) = String::from_utf8(bytes.to_vec()) else { return };
    let got = zoom_of(&text);
    if got.is_some() {
        for (b, k) in bytes.iter().zip(b"zoom=") {
            assert!(b == k);
        }
        assert!(bytes.iter().skip(5).all(u8::is_ascii_digit));
    }
    kani::cover!(got.is_some(), "a zoom");
    kani::cover!(got.is_none() & (bytes[0] == b'Z'), "a key in capitals");
}
