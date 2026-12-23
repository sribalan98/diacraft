use super::*;
use diacraft_testkit_base::base64::base64;

#[test]
fn base64_is_read_with_its_padding_and_white_space_and_nothing_else() {
    // "Man" "Ma" "M"
    assert_eq!(decode("TWFu").unwrap().1, b"Man");
    assert_eq!(decode("TWE=").unwrap().1, b"Ma");
    assert_eq!(decode("TQ==").unwrap().1, b"M");
    assert_eq!(decode(" TW\r\nFu\t").unwrap().1, b"Man");
    for bad in ["", "====", "TWF", "TW=u", "TWFu=", "TQ===", "TW Fu!", "TWF\u{e9}", "T\0Fu"] {
        assert_eq!(inspect(bad), Err(IconProblem::NotBase64), "{bad:?}");
    }
}

/// The decoder's answers that its padding and white-space rules keep: empty text, one padding, two, a character outside the alphabet, and a line break in the middle.
#[test]
fn padding_blanks_and_other_characters_read_as_the_decoder_rules_say() {
    assert_eq!(inspect(""), Err(IconProblem::NotBase64));
    assert_eq!(inspect("="), Err(IconProblem::NotBase64));
    assert_eq!(inspect("=="), Err(IconProblem::NotBase64));
    assert_eq!(inspect("Zg="), Err(IconProblem::NotBase64));
    assert_eq!(decode("Zg==").unwrap().1, b"f");
    assert_eq!(inspect("Z$=="), Err(IconProblem::NotBase64));
    assert_eq!(decode("Zm\n9v").unwrap().1, b"foo");
}

#[test]
fn the_kind_is_the_first_bytes() {
    let png = [0x89, b'P', b'N', b'G', 13, 10, 26, 10];
    assert_eq!(inspect(&base64(&png)).unwrap(), IconInfo { format: IconFormat::Png, bytes: 8 });
    assert_eq!(inspect(&base64(&[0, 0, 1, 0, 1, 0])).unwrap().format, IconFormat::Ico);
    assert_eq!(inspect(&base64(b"BM12")).unwrap().format, IconFormat::Bmp);
    assert_eq!(inspect(&base64(b"plain")).unwrap().format, IconFormat::Unknown);
    let mut emf = vec![1, 0, 0, 0];
    emf.resize(40, 0);
    emf.extend_from_slice(b" EMF");
    assert_eq!(inspect(&base64(&emf)).unwrap().format, IconFormat::Emf);
}

#[test]
fn an_icon_past_the_caps_is_refused_before_it_is_read_or_allocated() {
    let long = "A".repeat(MAX_ICON_TEXT + 4);
    assert_eq!(inspect(&long), Err(IconProblem::TooLarge));
    // Under the text cap and over the byte cap: 349,524 letters decode to 262,143 bytes; 349,528 to 262,146.
    let over = "A".repeat(4 * (MAX_ICON_BYTES / 3 + 1));
    assert_eq!(inspect(&over), Err(IconProblem::TooLarge));
    assert_eq!(decode(&over), Err(IconProblem::TooLarge));
    let fits = "A".repeat(4 * (MAX_ICON_BYTES / 3));
    assert_eq!(inspect(&fits).unwrap().bytes, MAX_ICON_BYTES / 3 * 3);
}
