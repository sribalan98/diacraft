//! The character sets of a WMF font: which letters the bytes of its text are, and where each one goes.

use diacraft_metafile::{Detail, Drawn, Picture, Placement, TextItem, parse};

use crate::build::*;
use crate::inspect::*;

/// A WMF with a window of 100 by 100 units, a font of `face` with the character set `set`, and a line, then `text` at (10, 20) with
/// `advances`, one for each byte.
fn picture_of(set: u8, face: &[u8], text: &[u8], advances: &[i16]) -> Picture {
    let mut font = i16s(&[-8, 0, 0, 0, 400]);
    font.extend([0, 0, 0, set, 0, 0, 0, 0]);
    font.extend_from_slice(face);
    font.push(0);
    let mut out = i16s(&[20, 10, i16::try_from(text.len()).unwrap()]);
    out.extend(u16s(&[0]));
    out.extend_from_slice(text);
    if !text.len().is_multiple_of(2) {
        out.push(0);
    }
    out.extend(i16s(advances));
    let records = [
        w(0x020B, &i16s(&[0, 0])),
        w(0x020C, &i16s(&[100, 100])),
        w(0x0325, &i16s(&[2, 0, 90, 100, 90])),
        w(0x02FB, &font),
        w(0x012D, &u16s(&[0])),
        w(0x0A32, &out),
    ];
    parse(&wmf(&records)).unwrap()
}

fn picture(set: u8, text: &[u8], advances: &[i16]) -> Picture {
    picture_of(set, b"Arial", text, advances)
}

fn text_of(pic: &Picture) -> &TextItem {
    let text = pic.items.iter().find_map(|i| if let Drawn::Text(t) = &i.drawn { Some(t) } else { None });
    text.unwrap_or_else(|| panic!("a text item: {:?}", pic.report))
}

fn letters(set: u8, bytes: &[u8]) -> String {
    text_of(&picture(set, bytes, &vec![5; bytes.len()])).text.clone()
}

/// The x of each letter's origin.
fn origins(pic: &Picture) -> Vec<f64> {
    let Placement::Origins(at) = &text_of(pic).placement else { panic!("a position for each letter: {:?}", text_of(pic).placement) };
    at.iter().map(|p| p[0]).collect()
}

fn at_each(found: &[f64], expected: &[f64]) -> bool {
    found.len() == expected.len() && found.iter().zip(expected).all(|(a, b)| near(*a, *b))
}

#[test]
fn a_cyrillic_font_reads_its_bytes_by_its_code_page() {
    // V46.
    let pic = picture(204, &[0xCF, 0xF0, 0xE8], &[5, 6, 5]);
    assert_eq!(text_of(&pic).text, "\u{41F}\u{440}\u{438}");
    assert!(at_each(&origins(&pic), &[10.0, 15.0, 21.0]), "{:?}", origins(&pic));
}

#[test]
fn a_character_of_two_bytes_takes_the_sum_of_its_two_advances() {
    // A Japanese font, one character of two bytes and one of one.
    let pic = picture(128, &[0x83, 0x65, 0x41], &[6, 4, 5]);
    assert_eq!(text_of(&pic).text, "\u{30C6}A");
    assert!(at_each(&origins(&pic), &[10.0, 20.0]), "{:?}", origins(&pic));
}

#[test]
fn each_character_set_of_the_table_is_read_by_its_code_page() {
    let cases: [(u8, &[u8], &str); 17] = [
        (0x00, &[0x93, 0x80], "\u{201C}\u{20AC}"),
        (0x01, &[0x96], "\u{2013}"),
        (0x4D, &[0x8E], "\u{E9}"),
        (0x80, &[0x82, 0xA0], "\u{3042}"),
        (0x81, &[0xC7, 0xD1], "\u{D55C}"),
        (0x86, &[0xD6, 0xD0], "\u{4E2D}"),
        (0x88, &[0xA4, 0xA4], "\u{4E2D}"),
        (0xA1, &[0xC1], "\u{391}"),
        (0xA2, &[0xF0], "\u{11F}"),
        (0xA3, &[0xF5], "\u{1A1}"),
        (0xB1, &[0xE0], "\u{5D0}"),
        (0xB2, &[0xC7], "\u{627}"),
        (0xBA, &[0xE0], "\u{105}"),
        (0xCC, &[0xC0], "\u{410}"),
        (0xDE, &[0xA1], "\u{E01}"),
        (0xEE, &[0x9A], "\u{161}"),
        (0xFF, &[0x82, 0xB0], "\u{E9}\u{2591}"),
    ];
    for (set, bytes, expected) in cases {
        assert_eq!(letters(set, bytes), expected, "character set {set:#04x}");
    }
}

#[test]
fn a_byte_with_no_character_gives_the_replacement_character_and_never_a_control_one() {
    let cases: [(u8, &[u8], &str); 3] = [(0x00, &[0x81], "\u{FFFD}"), (0x80, &[0x80], "\u{FFFD}"), (0x80, &[0x41, 0x83], "A\u{FFFD}")];
    for (set, bytes, expected) in cases {
        assert_eq!(letters(set, bytes), expected, "character set {set:#04x}, {bytes:02x?}");
    }
}

#[test]
fn a_tab_keeps_its_character_and_a_wmf_text_draws_as_the_same_emf_text() {
    let from_wmf = picture(0x00, &[0x41, 0x09, 0x42], &[5, 6, 7]);
    let from_emf = parse(&emf(&[font_record(1, -8, "Arial", 0, 0), r(37, &u32s(&[1])), text_record([10, 20], "A\tB", &[5, 6, 7], 0)])).unwrap();
    assert_eq!(text_of(&from_wmf).text, "A\tB");
    assert_eq!(text_of(&from_wmf), text_of(&from_emf));
}

#[test]
fn a_text_with_fewer_advances_than_bytes_is_placed_as_if_it_had_none() {
    // Three bytes, two advances.
    let pic = picture(128, &[0x83, 0x65, 0x41], &[6, 4]);
    assert_eq!(text_of(&pic).text, "\u{30C6}A");
    assert!(matches!(text_of(&pic).placement, Placement::Flow { .. }), "{:?}", text_of(&pic).placement);
}

#[test]
fn text_in_a_set_with_no_table_or_no_code_page_is_left_out_and_told() {
    // 0x82 is Johab (code page 1361); 0x03 is no value of the enumeration.
    for set in [0x82, 0x03] {
        let pic = picture(set, b"ab", &[5, 5]);
        assert!(!pic.items.iter().any(|i| matches!(i.drawn, Drawn::Text(_))), "set {set:#04x}: {:?}", pic.items);
        assert_eq!(pic.report.count(Detail::RecordSkipped), 1, "set {set:#04x}: {:?}", pic.report);
    }
}

#[test]
fn a_symbol_font_keeps_the_codes_of_its_bytes() {
    let pic = picture(2, b"ab", &[5, 5]);
    assert_eq!(text_of(&pic).text, "ab");
    assert!(text_of(&pic).font.symbol);
}

#[test]
fn a_face_name_is_read_by_the_code_page_of_its_character_set() {
    // MS Mincho as a Japanese system writes it.
    let pic = picture_of(128, &[0x82, 0x6C, 0x82, 0x72, 0x20, 0x96, 0xBE, 0x92, 0xA9], b"ab", &[5, 5]);
    assert_eq!(&*text_of(&pic).font.family, "\u{FF2D}\u{FF33} \u{660E}\u{671D}");
}
