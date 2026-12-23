//! The fuzz targets of `crates/proof/fuzz` run here on crafted inputs (the hostile ones a fuzzer is slow to reach), each bounded by a count.

#[path = "../../../../crates/proof/fuzz/src/lib.rs"]
mod law;

use diacraft_proof::{MAX_PIECE_BYTES, Options};

use crate::support::{all, check, held, sources};

fn pair(aff: &[u8], dic: &[u8]) -> Vec<u8> {
    let mut input = u16::try_from(aff.len()).expect("a short aff").to_le_bytes().to_vec();
    input.extend(aff);
    input.extend(dic);
    input
}

#[test]
fn crafted_word_lists_hold_the_law() {
    let _held = held();
    let long_line = "a".repeat(1_000_000);
    let many = "w\n".repeat(100_000);
    for data in [&b""[..], b"\xff\xfe", b"\xff\xfeA\x00", b"# only a comment\n", b"two words\n\x00\n", long_line.as_bytes(), many.as_bytes()] {
        law::custom_dictionary(data);
    }
}

#[test]
fn crafted_dictionary_pairs_hold_the_law() {
    let _held = held();
    let cases: [(&[u8], &[u8]); 5] = [
        (b"SET UTF-8\n", b"999999999\nx\n"),
        (b"SET UTF-8\nAF 65536\n", b"1\nx/1\n"),
        (b"SET UTF-8\nSFX A Y 1\nSFX A 0 s .\n", b"2\ncat/A\n/A\n"),
        (b"SET UTF-8\nREP 1000000\nREP a b\n", b"1\ncat\n"),
        (b"\xff\xfe\x00", b"\x00\x00"),
    ];
    for (aff, dic) in cases {
        law::dictionary_pair(&pair(aff, dic));
    }
    law::dictionary_pair(&[0xff, 0xff, 1]);
}

#[test]
fn crafted_texts_and_spans_hold_the_law() {
    let _held = held();
    law::check_text(b"\x02\x00\xff\x00\x00\x05\x01zzqx zzqx cat cat \xe6\xbc\xa2\xef\xbf\xbc\xff\xfe");
    let mut huge = vec![0_u8];
    huge.extend("zz".repeat(MAX_PIECE_BYTES).bytes());
    law::check_text(&huge);
    let mut dashes = vec![0_u8];
    dashes.extend("-'".repeat(50_000).bytes());
    law::check_text(&dashes);
}

#[test]
fn a_paragraph_of_many_words_and_one_of_a_million_letters_are_bounded() {
    let _held = held();
    let s = sources();
    let words = "zzqx ".repeat(100_000);
    let checked = check(&s, &words, &all(&words, "en-US"), &Options::default());
    assert_eq!(checked.findings.len(), 100_000);
    let letters = "q".repeat(999_999);
    assert!(check(&s, &letters, &all(&letters, "en-US"), &Options::default()).findings.is_empty());
}

#[test]
fn crafted_archives_hold_the_law() {
    let _held = held();
    for data in [&b""[..], b"PK\x05\x06", b"PK\x05\x06\0\0\0\0\xff\xff\xff\xff\xff\xff\xff\xff\xff\xff\0\0"] {
        law::add_dictionary_archive(data);
    }
}
