//! A `page` entry of DiaCraft's document file gives its page an `ID` (item 4). The model holds one `ID` for each page (`Document::validate`), as the reader keeps the
//! style sheets' `ID`s apart (`ext/docfile/styleids.rs`: the first claim of an `ID` stands, and a style that claims one another holds is numbered as one that claimed none), so an entry must
//! never give a page the `ID` another page of the drawing holds.

use std::collections::HashSet;

use diacraft_odg::{Limits, read};

use crate::ext::docfile_cost::file_of;
use crate::support::drawing::Drawing;
use crate::write::plan::write_core::custom;

const PATH: &str = "DiaCraft/document.xml";

/// A drawing of two pages, `page1` and `page2`, whose document file holds `entries`.
fn two_pages_with(entries: &str) -> Vec<u8> {
    let mut drawing = Drawing::a4().page(&custom("s1", "1cm")).page(&custom("s2", "1cm"));
    drawing.files.push((PATH.to_owned(), file_of(entries).into_bytes()));
    drawing.bytes()
}

/// The `ID`s of the pages of `bytes`, in the model's order, and the read's warnings.
fn ids_of(bytes: &[u8]) -> (Vec<u32>, Vec<String>, Result<(), diacraft_doc::DocError>) {
    let (doc, report) = read(bytes, &Limits::default()).unwrap_or_else(|e| panic!("the drawing reads: {e}"));
    (doc.pages.iter().map(|p| p.id).collect(), report.warnings, doc.validate())
}

/// The control: an entry that gives its page a free `ID` is read, so the case below reaches the entry.
#[test]
fn a_page_entry_gives_its_page_a_free_id() {
    let (ids, warnings, valid) = ids_of(&two_pages_with(r#"<diacraft:page name="page1" id="7"/>"#));
    assert_eq!(ids, [7, 1], "{warnings:?}");
    assert!(valid.is_ok(), "{valid:?}");
}

/// The markup numbers the pages by their places, 0 and 1, and the entry gives the first page `1`, the `ID` of the second. Red: both pages read as `ID` 1, with no word, and the model fails
/// its own audit (`DuplicatePageId`); what names page 1 (a background page's `BackPage`, a comment's page, a command's `page`) then finds the first of the two.
#[test]
fn a_page_entry_never_gives_its_page_the_id_another_page_holds() {
    let (ids, warnings, valid) = ids_of(&two_pages_with(r#"<diacraft:page name="page1" id="1"/>"#));
    let distinct: HashSet<u32> = ids.iter().copied().collect();
    assert_eq!(distinct.len(), ids.len(), "two pages hold one ID: {ids:?}; warnings {warnings:?}");
    assert!(valid.is_ok(), "{valid:?}");
}
