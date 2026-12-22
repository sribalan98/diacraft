use super::*;

const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

#[test]
fn every_byte_has_the_value_of_its_place_in_the_alphabet_or_none() {
    for byte in 0..=u8::MAX {
        let place = ALPHABET.iter().position(|&c| c == byte).map(|place| u8::try_from(place).unwrap_or(u8::MAX));
        assert_eq!(sextet(byte), place, "{byte:#04x}");
    }
}

#[test]
fn exactly_sixty_four_bytes_have_a_value_and_each_value_is_taken_once() {
    let values: Vec<u8> = (0..=u8::MAX).filter_map(sextet).collect();
    assert_eq!(values.len(), 64);
    let mut sorted = values;
    sorted.sort_unstable();
    assert_eq!(sorted, (0..64).collect::<Vec<u8>>());
}

#[test]
fn the_padding_a_blank_and_the_url_safe_characters_have_none() {
    for byte in [b'=', b' ', b'\t', b'\r', b'\n', b'-', b'_', 0, 0x80, 0xFF] {
        assert_eq!(sextet(byte), None, "{byte:#04x}");
    }
}
