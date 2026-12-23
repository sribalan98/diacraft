//! What the stamps and the digests of rows with long texts hold for the shapes after the one that needed them first.

use diacraft_doc::{Cell, CellName, Row, Section, Sheet, Text, TextPart, Value};

use std::sync::Arc;

use super::TextStamps;
use crate::ext::fingerprint::{RowDigests, format_fp};
use crate::limits::Limits;
use crate::read::Reader;

/// The row 0 whose font is a family of `bytes` bytes.
fn row_of_a_family(bytes: usize) -> Row {
    let mut row = Row { ix: Some(0), ..Row::default() };
    row.cells.insert(CellName::new("Font"), Cell::constant(Value::from_text(&"f".repeat(bytes))));
    row
}

/// The items that `reads` elements cost that each stamp `row`, and those of them that go with their element.
fn stamped(row: &Row, reads: usize) -> (u64, u64) {
    let limits = Limits::default();
    let (mut r, mut stamps) = (Reader::new(&limits), TextStamps::default());
    for _ in 0..reads {
        let start = r.child_start();
        stamps.row(&mut r, row).unwrap();
        r.child_done(start);
    }
    (r.report.work.items, r.report.work.shape_items)
}

#[test]
fn what_is_kept_of_a_row_with_a_long_text_does_not_go_with_the_shape_it_was_made_for() {
    let row = row_of_a_family(70);
    let (charged, with_the_shape) = stamped(&row, 1);
    assert!(charged > 0, "the long text is hashed");
    assert_eq!(with_the_shape, 0, "the stamp, its key and its cell are kept, and take more than the hash was charged");
    assert_eq!(stamped(&row, 5), (charged, 0), "the shapes after it make nothing");
}

#[test]
fn what_is_kept_of_the_digest_of_a_row_with_a_long_text_is_said_once() {
    let mut characters = Section::new("Character", None);
    characters.rows = vec![Arc::new(row_of_a_family(70))].into_iter().collect();
    let mut sheet = Sheet::default();
    sheet.sections.push(Arc::new(characters));
    let text = Text { parts: vec![TextPart::Cp(0), TextPart::Chars(Arc::from("it"))], ..Text::default() };
    let mut digests = RowDigests::default();
    let mut held = || {
        format_fp(&text, &sheet, &mut 0, &mut digests);
        digests.take_held()
    };
    assert!(held() > 0, "the digest, its key and its cell are kept");
    assert_eq!(held(), 0, "and a text after it keeps nothing more");
}
