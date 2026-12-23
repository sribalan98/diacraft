//! What a save says when a page was taken out of the drawing.

use diacraft_testkit::package::{PageSpec, VsdxBuilder, cell, shape};
use diacraft_vsdx::{OriginalBytes, WriteOptions, write_with};

use crate::read_ok;

#[test]
fn a_page_that_no_comment_and_no_published_page_names_is_taken_out_with_no_word_of_them() {
    let page = |id: u32, name: &str| PageSpec::new(id, name).shapes(&shape(1, &cell("PinX", "1")));
    let original = VsdxBuilder::new().page(page(1, "A")).page(page(2, "B")).build();
    let (doc, _) = read_ok(&original);
    assert!(doc.comments.is_empty(), "nothing names the page");
    let mut edited = doc.clone();
    edited.pages.remove(1).unwrap();
    let written = write_with(&edited, Some(&OriginalBytes { bytes: &original, baseline: Some(&doc) }), &WriteOptions::default()).unwrap();
    assert_eq!(read_ok(&written.bytes).0.pages.len(), 1);
    let of_the_page: Vec<&String> = written.warnings.iter().filter(|words| words.contains("comments") || words.contains("published")).collect();
    assert!(of_the_page.is_empty(), "nothing named the page, and the save says {of_the_page:?}");
}
