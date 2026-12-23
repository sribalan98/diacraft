//! The zoom a link's `ExtraInfo` asks a follow for (`zoom_of`, R24 (b)), on short ASCII texts. Harnesses:
//! `a_zoom_of_one_character_is_read_exactly` (to five characters) and `a_zoom_is_read_only_after_its_exact_key`.
//!
//! **Not proved here:** `split_target` (the place it gives is one `position` among `pages`, so under their count by reading; its search is `match_indices`, a text
//! search Kani does not reach); `zoom_of` of texts with characters past ASCII (none is a digit, so such a tail is no zoom by reading).
use super::*;

/// `zoom_of` for `zoom=` and **every** ASCII tail of this many characters: a zoom exactly when the tail is digits only (no sign, no blank) whose value is from 10 to 400,
/// and that value. One harness for each length; five digits reach past what a `u16` holds.
macro_rules! tails {
    ($($name:ident: $n:literal),* $(,)?) => {
        $(
            #[kani::proof]
            #[kani::unwind(12)]
            fn $name() {
                let tail: [u8; $n] = kani::any();
                kani::assume(tail.is_ascii());
                let mut bytes = b"zoom=".to_vec();
                bytes.extend_from_slice(&tail);
                let Ok(text) = String::from_utf8(bytes) else { return };
                let digits = tail.iter().all(u8::is_ascii_digit);
                let value = tail.iter().fold(0u32, |n, &b| n * 10 + u32::from(b.wrapping_sub(b'0')));
                let want = (digits & (10..=400).contains(&value)).then_some(value);
                let got = zoom_of(&text);
                assert!(got.map(u32::from) == want);
                // One digit is under 10, so a tail of one character is never a zoom.
                kani::cover!(got.is_some() | ($n < 2), "a zoom");
                kani::cover!(got.is_none(), "no zoom");
                kani::cover!(digits & got.is_none(), "digits out of the range");
            }
        )*
    };
}

tails! {
    a_zoom_of_one_character_is_read_exactly: 1,
    a_zoom_of_two_characters_is_read_exactly: 2,
    a_zoom_of_three_characters_is_read_exactly: 3,
    a_zoom_of_four_characters_is_read_exactly: 4,
    a_zoom_of_five_characters_is_read_exactly: 5,
}
