//! The base64 decoder: for every byte and every state, with no text of a symbolic length.

use diacraft_container::base64::sextet;

use super::{Decoder, Refused};

/// Any state the decoder can be in: fewer than four characters held, padding only behind two or three of them, and the bits of those alone.
fn any_state() -> Decoder {
    let (bits, held, padding): (u32, u8, u8) = (kani::any(), kani::any(), kani::any());
    kani::assume(held < 4 && padding <= 2);
    kani::assume(padding == 0 || (held >= 2 && held + padding <= 4));
    kani::assume(bits < 1 << (6 * held));
    Decoder { bits, held, padding }
}

/// The alphabet is 64 characters, each with a value of its own.
#[kani::proof]
fn the_alphabet_gives_each_character_a_value_of_its_own() {
    let (a, b): (u8, u8) = (kani::any(), kani::any());
    if let Some(value) = sextet(a) {
        assert!(value < 64);
        assert!(a == b || sextet(b) != Some(value));
    }
    kani::cover!(sextet(a) == Some(0), "the first");
    kani::cover!(sextet(a) == Some(63), "the last");
    kani::cover!(sextet(a).is_none(), "no character of the alphabet");
}

/// One character from any state: the state stays one the decoder can be in, a byte comes out exactly with the second, third and fourth character of a group, and
/// nothing overflows. So a text of `n` characters gives at most three bytes for each four of them.
#[kani::proof]
fn a_step_keeps_the_state_and_gives_a_byte_for_every_character_of_a_group_but_the_first() {
    let before = any_state();
    let byte: u8 = kani::any();
    let mut after = before;
    let out = after.take(byte);
    let blank = matches!(byte, b' ' | b'\t' | b'\r' | b'\n');
    let character = sextet(byte).is_some();
    // Each cover stands in its arm after the last branch: the compiler copies one that stands between branches on the same value, and a copy is then out of reach.
    match out {
        Ok(out) => {
            let given = out.is_some();
            assert!(after.held < 4 && after.padding <= 2 && after.held + after.padding <= 4);
            assert!(after.padding == 0 || after.held >= 2);
            assert!(after.bits < 1 << (6 * after.held));
            assert!(given == (character && before.held >= 1));
            assert!(!blank || after == before);
            assert!(!character || after.held == (before.held + 1) % 4);
            kani::cover!(given & (before.held == 3), "the last byte of a group");
            kani::cover!(!given & (byte == b'='), "padding");
        }
        Err(refused) => {
            assert!(refused == Refused::Invalid && !blank);
            assert!(!character || before.padding > 0);
            kani::cover!(byte == b'=', "padding out of its place");
            kani::cover!(character, "a character after the padding");
        }
    }
}

/// The four characters of any three bytes give those bytes back, and the group ends whole.
#[kani::proof]
fn a_group_gives_back_the_bytes_it_was_made_of() {
    let characters: [u8; 4] = kani::any();
    let values = characters.map(sextet);
    let [Some(a), Some(b), Some(c), Some(d)] = values else { return };
    let mut decoder = Decoder::default();
    let out = characters.map(|character| decoder.take(character));
    assert!(out[0] == Ok(None));
    assert!(out[1] == Ok(Some((a << 2) | (b >> 4))));
    assert!(out[2] == Ok(Some((b << 4) | (c >> 2))));
    assert!(out[3] == Ok(Some((c << 6) | d)));
    assert!(decoder == Decoder::default() && decoder.end().is_ok());
    kani::cover!(a == 63 && d == 0, "a group");
}

/// The end of a text: a lone character and padding that was begun and not ended are refused, and nothing else is.
#[kani::proof]
fn a_text_ends_after_a_whole_group_or_one_of_two_or_three_characters() {
    let state = any_state();
    let whole = state.held != 1 && (state.padding == 0 || state.held + state.padding == 4);
    assert!(state.end().is_ok() == whole);
    kani::cover!(whole && state.held == 2 && state.padding == 2, "padded");
    kani::cover!(!whole && state.padding == 1, "padding of one where two are due");
}
