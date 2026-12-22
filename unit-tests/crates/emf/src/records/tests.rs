use super::*;
use crate::Refusal;

#[test]
fn a_record_is_padded_to_words_and_held_to_the_byte_cap() {
    let mut out = Out::new(40);
    out.rec(99, 5).unwrap().bytes(&[1, 2, 3, 4, 5]);
    assert_eq!(out.len(), 16);
    assert_eq!(&out.bytes[4..8], &16u32.to_le_bytes());
    assert_eq!(&out.bytes[8..16], &[1, 2, 3, 4, 5, 0, 0, 0]);
    out.simple(7, &[1, 2, 3, 4]);
    assert_eq!(out.len(), 40);
    out.simple(8, &[]);
    assert_eq!(out.refused, Some(Refusal::Bytes(40)));
    assert_eq!(out.len(), 40, "nothing past the cap is written");
    assert_eq!(out.records(), 2);
}

#[test]
fn a_short_record_is_padded_and_a_long_one_cut_to_its_size() {
    let mut out = Out::new(1_000);
    out.rec(1, 8).unwrap().u32(5);
    out.rec(2, 4).unwrap().u32(6).u32(7);
    assert_eq!(out.bytes, [1, 0, 0, 0, 16, 0, 0, 0, 5, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 12, 0, 0, 0, 6, 0, 0, 0]);
}
