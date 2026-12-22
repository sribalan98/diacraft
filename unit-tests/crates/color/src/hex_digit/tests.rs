use super::*;

#[test]
fn every_byte_is_the_digit_the_standard_library_reads_or_none() {
    for b in 0..=u8::MAX {
        let expected = char::from(b).to_digit(16).map(|d| u8::try_from(d).unwrap());
        assert_eq!(hex_digit(b), expected, "byte {b:#04x}");
    }
}
