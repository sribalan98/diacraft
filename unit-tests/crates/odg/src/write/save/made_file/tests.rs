use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, Page, Value};

use super::*;
use crate::write::{MOST_READ_BACK, WriteOptions};

/// The package of a drawing of one empty page.
fn package() -> Vec<u8> {
    let mut doc = Document::new_blank();
    let mut page = Page::new(0, "Page");
    let mut sheet = (*page.sheet).clone();
    for (name, value) in [("PageWidth", "11"), ("PageHeight", "8.5")] {
        sheet.cells.insert(CellName::new(name), Cell::constant(Value::from_text(value)));
    }
    page.sheet = Arc::new(sheet);
    doc.pages.push(Arc::new(page));
    crate::write_with(&doc, None, &WriteOptions::default()).unwrap().bytes
}

/// However many checks ask, the file is read once, and charged once.
#[test]
fn the_file_is_read_once_for_all_who_ask() {
    let (bytes, limits) = (package(), Limits::default());
    let mut work = WriteWork::default();
    let mut made = MadeFile::of(&bytes);
    assert_eq!((work.read_back_bytes, work.scan_bytes), (0, 0), "nobody asked");
    let pages = made.get(&limits, &mut work).unwrap().0.pages.len();
    let again = made.get(&limits, &mut work).unwrap();
    assert_eq!((again.0.pages.len(), again.1.index.pages()), (pages, pages));
    assert_eq!((work.read_back_bytes, work.scan_bytes), (bytes.len() as u64, bytes.len() as u64));
}

/// A file that does not read is a save refused in words, and so is one that the save has no bytes left to scan.
#[test]
fn a_file_that_does_not_read_is_refused_in_words() {
    let limits = Limits::default();
    let refused = MadeFile::of(&[0u8; 8]).get(&limits, &mut WriteWork::default()).map(|_| ());
    assert!(matches!(&refused, Err(WriteError::SelfCheck(words)) if words.starts_with("the file made does not read again")), "{refused:?}");
    let bytes = package();
    let mut work = WriteWork { scan_bytes: limits.max_write_bytes, ..WriteWork::default() };
    assert!(matches!(MadeFile::of(&bytes).get(&limits, &mut work).map(|_| ()), Err(WriteError::Limit { .. })));
    assert_eq!(work.read_back_bytes, 0, "refused before the read");
}

#[test]
fn a_file_past_the_most_a_check_reads_is_told_from_one_of_that_size() {
    assert!(!MadeFile::of(&vec![0u8; MOST_READ_BACK]).is_past_the_most());
    assert!(MadeFile::of(&vec![0u8; MOST_READ_BACK + 1]).is_past_the_most());
}
