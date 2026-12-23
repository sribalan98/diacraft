use super::*;

#[test]
fn a_place_counts_lines_and_characters_from_one_after_a_byte_order_mark() {
    assert_eq!(Place::of(b"<a>", 0), Place { line: 1, column: 1 });
    assert_eq!(Place::of(b"<a>\n <b", 5), Place { line: 2, column: 2 });
    let marked = [&[0xEF, 0xBB, 0xBF][..], "<\u{e9}\u{e9}>".as_bytes()].concat();
    assert_eq!(Place::of(&marked, 8), Place { line: 1, column: 4 }, "two characters of two bytes each");
    assert_eq!(Place::of(b"<a>", 99), Place { line: 1, column: 4 }, "past the end is the end");
    let utf16: Vec<u8> = [0xFF, 0xFE].into_iter().chain("<a>\n<b".encode_utf16().flat_map(u16::to_le_bytes)).collect();
    assert_eq!(Place::of(&utf16, 5), Place { line: 2, column: 2 });
}
