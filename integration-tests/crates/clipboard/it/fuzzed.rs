//! The fuzz target `x11_selection` of `crates/clipboard/fuzz` run here: the law of its library (`fuzz/src/lib.rs`, included below) held to hand-made hostile inputs
//! and to random ones, each in bounded time.

#[path = "../../../../crates/clipboard/fuzz/src/lib.rs"]
mod law;

use proptest::prelude::*;

/// The law over `input`.
fn holds_the_law(input: &[u8]) {
    law::x11_selection(input);
}

/// The crafted streams of one byte over and over: every operation, event, owner and property of one kind, for a long time.
fn crafted_streams(mut each: impl FnMut(&[u8])) {
    each(&[]);
    for chunk in [0u8, 1, 63, 255] {
        for kind in 0..=255u8 {
            let mut input = vec![chunk];
            input.extend(std::iter::repeat_n(kind, 4_000));
            each(&input);
        }
    }
}

/// A long stream of every byte.
fn long_stream() -> Vec<u8> {
    (0..200_000u32).map(|n| (n.wrapping_mul(2_654_435_761) >> 24) as u8).collect()
}

/// The crafted web maps, each after each of the four first bytes.
fn crafted_web_maps(mut each: impl FnMut(&[u8])) {
    let maps: [&[u8]; 6] = [
        &br#"{"application/x-diacraft-shapes":"Web Custom Format0"}"#[..],
        br#"{"application/x-diacraft-shapes":"Web Custom Format999999999999999999999"}"#,
        br#"{"application/x-diacraft-shapes":0}"#,
        br#"[[[[[[[[[[[[[[[["#,
        &[b'{'; 70_000],
        &[0; 64],
    ];
    for map in maps {
        for first in 0..4_u8 {
            let mut input = vec![first];
            input.extend_from_slice(map);
            each(&input);
        }
    }
}

#[test]
fn crafted_streams_of_one_kind_hold_the_law() {
    let mut checked = 0usize;
    crafted_streams(|input| {
        holds_the_law(input);
        checked += 1;
    });
    assert_eq!(checked, 1 + 4 * 256);
}

#[test]
fn a_long_stream_of_every_byte_holds_the_law() {
    holds_the_law(&long_stream());
}

/// A NUL between CR and LF leaves two line breaks, wherever it is: between other text, at the start and at the end.
#[test]
fn text_of_cr_nul_lf_holds_the_law() {
    for text in [&b"a\r\0\nb"[..], b"\r\0\n", b"a\r\0\n", b"\r\0\nb", b"a\r\0\n\r\0\n"] {
        let mut input = vec![0u8];
        input.extend_from_slice(text);
        holds_the_law(&input);
    }
}

#[test]
fn crafted_web_maps_hold_the_law() {
    let mut checked = 0usize;
    crafted_web_maps(|input| {
        law::web_format_map(input);
        checked += 1;
    });
    assert_eq!(checked, 4 * 6);
}

/// The crafted streams and the long one.
#[test]
#[ignore = "real time"]
fn the_crafted_streams_end_within_ten_seconds() {
    crafted_streams(|input| {
        law::x11_selection(input);
    });
    law::x11_selection(&long_stream());
}

/// The crafted web maps.
#[test]
#[ignore = "real time"]
fn the_crafted_web_maps_end_within_ten_seconds() {
    crafted_web_maps(law::web_format_map);
}

proptest! {
    #![proptest_config(ProptestConfig { cases: 2_000, ..ProptestConfig::default() })]

    #[test]
    fn random_web_maps_hold_the_law(input in proptest::collection::vec(any::<u8>(), 0..400)) {
        law::web_format_map(&input);
    }

    #[test]
    fn random_streams_hold_the_law(input in proptest::collection::vec(any::<u8>(), 0..3_000)) {
        holds_the_law(&input);
    }
}
