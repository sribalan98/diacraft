use super::{line_of, turns_text_round};

#[test]
fn the_characters_that_turn_text_round_and_the_two_noncharacters_are_told() {
    for c in ['\u{202a}', '\u{202b}', '\u{202c}', '\u{202d}', '\u{202e}', '\u{2066}', '\u{2067}', '\u{2068}', '\u{2069}', '\u{fffe}', '\u{ffff}'] {
        assert!(turns_text_round(c), "U+{:04X}", u32::from(c));
    }
    for c in ['a', '\u{2029}', '\u{2065}', '\u{206a}', '\u{fffd}'] {
        assert!(!turns_text_round(c), "U+{:04X}", u32::from(c));
    }
}

#[test]
fn a_line_ends_at_lf_at_cr_lf_or_at_a_cr_alone() {
    assert_eq!([0, 1, 2, 3].map(|at| line_of(b"a\nb", at)), [1, 1, 2, 2]);
    assert_eq!([0, 1, 2, 3, 4].map(|at| line_of(b"a\r\nb", at)), [1, 1, 2, 2, 2]);
    assert_eq!([0, 1, 2, 3].map(|at| line_of(b"a\rb", at)), [1, 1, 2, 2]);
}

/// The CR the offset is on has not ended its line yet.
#[test]
fn a_cr_at_the_offset_is_on_the_line_it_ends() {
    assert_eq!(line_of(b"a\rb", 1), 1);
    assert_eq!(line_of(b"a\r\nb", 1), 1);
}

#[test]
fn an_offset_past_the_end_is_the_end() {
    assert_eq!(line_of(b"a\nb", 99), 2);
    assert_eq!(line_of(b"a\r", usize::MAX), 2);
    assert_eq!(line_of(b"", 5), 1);
}
