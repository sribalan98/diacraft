use super::*;

/// The first eight words of each seed.
const SPLITMIX: [(u64, [u64; 8]); 3] = [
    (
        0,
        [
            0xE220_A839_7B1D_CDAF,
            0x6E78_9E6A_A1B9_65F4,
            0x06C4_5D18_8009_454F,
            0xF88B_B8A8_724C_81EC,
            0x1B39_896A_51A8_749B,
            0x53CB_9F0C_747E_A2EA,
            0x2C82_9ABE_1F45_32E1,
            0xC584_133A_C916_AB3C,
        ],
    ),
    (
        1,
        [
            0x910A_2DEC_8902_5CC1,
            0xBEEB_8DA1_658E_EC67,
            0xF893_A2EE_FB32_555E,
            0x71C1_8690_EE42_C90B,
            0x71BB_54D8_D101_B5B9,
            0xC34D_0BFF_9015_0280,
            0xE099_EC6C_D736_3CA5,
            0x85E7_BB0F_1227_8575,
        ],
    ),
    (
        0xD1AC_4AF7,
        [
            0x911C_721C_F4A3_A8B9,
            0xFC3C_BA9B_B9DF_FA1E,
            0xC4DE_BAA2_47AB_618E,
            0xBA81_0EDD_2A01_2DD8,
            0x0EF4_FD78_D091_6B91,
            0xC12B_4511_9C4C_9988,
            0x3BFD_4992_11BD_954B,
            0xC1D2_2B6C_CAD6_DB62,
        ],
    ),
];

#[test]
fn a_splitmix_stream_gives_the_pinned_words_of_its_seed() {
    for (seed, words) in SPLITMIX {
        let mut stream = SplitMix(seed);
        assert_eq!((0..8).map(|_| stream.next()).collect::<Vec<_>>(), words, "seed {seed:#X}");
    }
}

#[test]
fn a_number_below_a_bound_is_the_next_word_reduced_and_a_bound_of_nothing_still_takes_a_step() {
    let mut stream = SplitMix(1);
    // The first four words of seed 1, each reduced by its bound.
    for (n, pinned) in [(1, 0), (2, 1), (7, 1), (1000, 235)] {
        assert_eq!(stream.below(n), pinned, "below {n}");
    }
    assert_eq!(stream.below(0), 0);
    // The bound of nothing took the fifth word, so the next is the sixth.
    assert_eq!(stream.next(), SPLITMIX[1].1[5]);
}

#[test]
fn xorshift_bytes_are_the_pinned_bytes_of_their_seed() {
    let pinned: [(u64, [u8; 8]); 3] =
        [(0, [0, 6, 47, 3, 176, 2, 8, 193]), (1, [174, 185, 145, 12, 224, 206, 68, 46]), (2999, [248, 219, 161, 186, 197, 19, 185, 177])];
    for (seed, bytes) in pinned {
        assert_eq!(xorshift_bytes(seed, 8), bytes, "seed {seed}");
    }
    assert!(xorshift_bytes(1, 0).is_empty());
    assert_eq!(xorshift_bytes(1, 100).get(..8), Some(&pinned[1].1[..]));
}

#[test]
fn nibble_bytes_are_the_pinned_bytes_of_their_seed_cut_to_the_length() {
    let pinned: [(u64, [u8; 11]); 3] =
        [(1, [1, 0, 2, 0, 0, 0, 0, 0, 1, 4, 1]), (7, [7, 1, 14, 3, 1, 0, 0, 0, 4, 13, 1]), (20, [4, 5, 10, 10, 5, 0, 0, 0, 14, 5, 1])];
    for (seed, bytes) in pinned {
        assert_eq!(nibble_bytes(11, seed), bytes, "seed {seed}");
        assert_eq!(nibble_bytes(8, seed), bytes[..8], "seed {seed}");
    }
    assert!(nibble_bytes(0, 7).is_empty());
    assert_eq!(nibble_bytes(16, 0), vec![0; 16], "the seed of nothing stays nothing");
}
