//! The guard of the CSV writer on short texts.
//!
//! **Not proved here:** texts with characters past ASCII (a blank there is Unicode's, and so are the four full-width formula signs), and longer texts. The unit tests
//! hold them.
use super::writer::{is_plain_number, would_run};

macro_rules! guard_harnesses {
    ($($name:ident: $n:literal),* $(,)?) => {
        $(
            /// `would_run` for **every** ASCII text of this many characters: guarded exactly when it starts with a tab, a CR or an LF, or its first character that is
            /// not a blank is `=`, `+`, `-` or `@` and what follows the blanks is no plain number; so a plain number is never guarded.
            #[kani::proof]
            #[kani::unwind(9)]
            fn $name() {
                let bytes: [u8; $n] = kani::any();
                kani::assume(bytes.is_ascii());
                let Ok(text) = String::from_utf8(bytes.to_vec()) else { return };
                let guarded = would_run(&text);
                let first = bytes.iter().position(|&b| !blank(b));
                let starts_a_line = matches!(bytes[0], b'\t' | b'\r' | b'\n');
                let formula = first.is_some_and(|i| matches!(bytes[i], b'=' | b'+' | b'-' | b'@'));
                let plain = first.is_some_and(|i| is_plain_number(&text[i..]));
                assert!(guarded == (starts_a_line || (formula && !plain)));
                if is_plain_number(&text) {
                    assert!(!guarded);
                }
                kani::cover!(guarded & !starts_a_line, "a formula");
                kani::cover!(!guarded & formula, "a signed number");
                kani::cover!(guarded & starts_a_line, "a tab, CR or LF first");
            }
        )*
    };
}

guard_harnesses! {
    a_cell_of_four_characters_is_guarded_exactly_when_it_would_run_as_a_formula: 4,
    a_cell_of_six_characters_is_guarded_exactly_when_it_would_run_as_a_formula: 6,
}

/// A blank as `char::is_whitespace` reads an ASCII character.
fn blank(b: u8) -> bool {
    matches!(b, b' ' | b'\t' | b'\n' | 0x0B | 0x0C | b'\r')
}
