use super::*;

/// The decoder's answers that its padding and white-space rules keep: empty text, one padding, two, a character outside the alphabet, and a line break in the middle.
#[test]
fn padding_blanks_and_other_characters_read_as_the_decoder_rules_say() {
    assert_eq!(base64_decode("").as_deref(), Some(b"".as_slice()));
    assert_eq!(base64_decode("="), None);
    assert_eq!(base64_decode("=="), None);
    assert_eq!(base64_decode("Zg="), None);
    assert_eq!(base64_decode("Zg==").as_deref(), Some(b"f".as_slice()));
    assert_eq!(base64_decode("Z$=="), None);
    assert_eq!(base64_decode("Zm\n9v"), None);
}
