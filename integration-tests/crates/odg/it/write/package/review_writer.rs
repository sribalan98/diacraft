//! An unedited Save As writes the save's time into `meta.xml` when it can, and says so when the part cannot be dated.

use std::sync::Arc;

use diacraft_odg::{OriginalPackage, SaveNote, WriteOptions, write_with};

use crate::support::drawing::Drawing;
use crate::write::plan::write_core::open_bytes;

/// A `meta.xml` with no `office:meta` cannot take `dc:date`: the part is left as it is and the save says it was not updated.
#[test]
fn an_unedited_save_as_that_cannot_date_its_meta_part_says_so() {
    let meta = concat!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n",
        r#"<office:document-meta xmlns:office="urn:oasis:names:tc:opendocument:xmlns:office:1.0" office:version="1.3"><office:body/></office:document-meta>"#
    );
    let mut drawing = Drawing::a4().page("");
    drawing.meta = Some(meta.to_owned());
    let open = open_bytes(drawing.bytes());
    let options = WriteOptions { modified: Some(Arc::from("2031-04-05T06:07:08Z")), save_as: true, ..WriteOptions::default() };
    let saved = write_with(&open.doc, Some(&OriginalPackage { bytes: &open.bytes, index: &open.index }), &options).unwrap_or_else(|e| panic!("{e}"));
    assert!(!saved.edited, "the model is not edited");
    assert_eq!(saved.notes, vec![SaveNote::MetaNotUpdated]);
}
