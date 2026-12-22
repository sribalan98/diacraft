//! The text between the fields of `office:meta` that is no layout is kept where it stood (`read/kept/keep.rs`, `meta_fields`: "A comment, an instruction or text that is no layout: kept where it
//! stood"). Layout is XML's white space (space, tab, line feed, carriage return), as every other reader of the crate tells it (`package.rs`, `diff.rs`, `sheetxml::passthrough::is_blank`).

use diacraft_doc::RawNode;

use crate::support::drawing::{Drawing, meta_with};
use crate::write::plan::write_core::custom;

/// The texts the model keeps beside the fields of `meta.xml`, for a meta that holds `fields` after its generator.
fn kept_texts(fields: &str) -> Vec<String> {
    let mut drawing = Drawing::a4().page(&custom("s1", "1cm"));
    drawing.meta = Some(meta_with("Test/1", fields));
    let (doc, _) = drawing.read();
    let odf = &doc.ext.get().expect("the drawing's ODF data").odf;
    odf.meta.iter().filter_map(|p| if let RawNode::Text(t) = &p.node { Some(t.to_string()) } else { None }).collect()
}

/// The control: a word between two fields is no layout, and is kept.
#[test]
fn a_word_between_two_fields_of_meta_is_kept() {
    let texts = kept_texts("<dc:title>T</dc:title>word<dc:subject>S</dc:subject>");
    assert_eq!(texts, ["word"]);
}

/// A no-break space (U+00A0) is no white space of XML, so it is no layout. Red: `is_layout` asks `char::is_whitespace`, which is Unicode's, and the text is dropped: a save of the meta from
/// the model (an edited property, a Save As) writes the fields without it.
#[test]
fn a_no_break_space_between_two_fields_of_meta_is_kept() {
    let texts = kept_texts("<dc:title>T</dc:title>\u{a0}<dc:subject>S</dc:subject>");
    assert_eq!(texts, ["\u{a0}"]);
}
