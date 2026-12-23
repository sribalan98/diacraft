//! What a save does with the list of published pages of the document part when a page is taken out.

use std::sync::Arc;

use diacraft_doc::SnapWords;
use diacraft_testkit::package::{PageSpec, VsdxBuilder, cell, shape};
use diacraft_vsdx::{OriginalBytes, WriteOptions, write_with};

use crate::read_ok;
use crate::write::model::model_writer::{DOC, parts, text_of};

/// A drawing of the pages `ids`, whose document part lists the pages `published` as published ones.
fn drawing(ids: &[u32], published: &[u32]) -> Vec<u8> {
    let rows: String = published.iter().map(|id| format!("<PublishedPage ID=\"{id}\"/>")).collect();
    let mut builder = VsdxBuilder::new().document_extra(&format!("<PublishSettings>{rows}<RefreshableData ID=\"3\"/></PublishSettings>"));
    for id in ids {
        builder = builder.page(PageSpec::new(*id, &format!("P{id}")).shapes(&shape(1, &cell("PinX", "1"))));
    }
    builder.build()
}

#[test]
fn a_page_taken_out_is_taken_out_of_the_published_pages() {
    let original = drawing(&[1, 2], &[1, 2]);
    let (doc, _) = read_ok(&original);
    let mut edited = doc.clone();
    edited.pages.remove(1).unwrap();
    let saved = write_with(&edited, Some(&OriginalBytes { bytes: &original, baseline: Some(&doc) }), &WriteOptions::default()).unwrap();
    let model_saved = write_with(&edited, None, &WriteOptions::default()).unwrap();
    for (writer, written) in [("the save into the file", &saved), ("the model writer", &model_saved)] {
        let text = text_of(&written.bytes, DOC);
        assert!(text.contains("<PublishedPage ID=\"1\"/>"), "{writer} keeps the page that stays: {text}");
        assert!(!text.contains("<PublishedPage ID=\"2\"/>"), "{writer} keeps a row of a page that went: {text}");
        assert!(text.contains("<RefreshableData ID=\"3\"/>"), "{writer} keeps the rest of the list: {text}");
    }
}

#[test]
fn a_page_taken_out_that_no_published_page_names_leaves_the_document_part_as_it_was() {
    let original = drawing(&[1, 2], &[1]);
    let (doc, _) = read_ok(&original);
    let mut edited = doc.clone();
    edited.pages.remove(1).unwrap();
    let written = write_with(&edited, Some(&OriginalBytes { bytes: &original, baseline: Some(&doc) }), &WriteOptions::default()).unwrap();
    assert_eq!(parts(&written.bytes).get(DOC), parts(&original).get(DOC));
}

#[test]
fn a_page_taken_out_that_no_published_page_names_leaves_a_change_of_the_words_patched_byte_for_byte() {
    let settings = r#"<DocumentSettings TopPage="0"><GlueSettings>9</GlueSettings><SnapSettings>3</SnapSettings></DocumentSettings>"#;
    let page = |id: u32| PageSpec::new(id, &format!("P{id}")).shapes(&shape(1, &cell("PinX", "1")));
    let original = VsdxBuilder::new()
        .document_extra(settings)
        .document_extra(r#"<PublishSettings><PublishedPage ID="1"/></PublishSettings>"#)
        .page(page(1))
        .page(page(2))
        .build();
    let (doc, _) = read_ok(&original);
    let mut edited = doc.clone();
    edited.pages.remove(1).unwrap();
    edited.set_snap_words(&SnapWords { snap: Some(Arc::from("2")), ..doc.snap_words() });
    let written = write_with(&edited, Some(&OriginalBytes { bytes: &original, baseline: Some(&doc) }), &WriteOptions::default()).unwrap();
    let expected = text_of(&original, DOC).replace("<SnapSettings>3</SnapSettings>", "<SnapSettings>2</SnapSettings>");
    assert_eq!(text_of(&written.bytes, DOC), expected, "only the word moved");
}
