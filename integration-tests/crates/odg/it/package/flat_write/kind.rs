//! The helpers that save a flat template as a template or as a drawing, and write the media type under a prefix the root binds.

use diacraft_odg::{Limits, OriginalPackage, Variant, WriteOptions, read, sniff, write_with};

use super::{save, save_as, second_save_is_no_edit_as, text_of};
use crate::package::flat::{Flat, MIME};
use crate::write::plan::write_core::{Open, move_by, open_bytes};

/// Saved as the kind it is, asked or not: the bytes.
pub(super) fn saved_as_the_kind_it_is(o: &Open) {
    for asked in [None, Some(Variant::Template)] {
        let saved = write_with(
            &o.doc,
            Some(&OriginalPackage { bytes: &o.bytes, index: &o.index }),
            &WriteOptions { variant: asked, ..WriteOptions::default() },
        )
        .unwrap();
        assert_eq!((saved.edited, saved.bytes == o.bytes), (false, true), "{asked:?}");
    }
}

/// As a drawing: only the root's media type changes, and the drawing it gives is the drawing the template was made from, byte for byte.
pub(super) fn saved_as_a_drawing_changes_only_the_root_media_type(o: &Open, drawing: &Flat) {
    let saved = save_as(&o.doc, &o.bytes, &o.index, Variant::Drawing).unwrap();
    assert!(!saved.edited, "a change of kind alone is no edit");
    assert_eq!(text_of(&saved.bytes), drawing.text());
    assert_eq!(sniff(&saved.bytes), Some(Variant::Drawing));
    second_save_is_no_edit_as(&o.doc, &saved, Variant::Drawing);
}

/// The other way.
pub(super) fn saved_as_a_template_changes_only_the_root_media_type(drawing: &Flat, template: &Flat) {
    let o = open_bytes(drawing.bytes());
    let saved = save_as(&o.doc, &o.bytes, &o.index, Variant::Template).unwrap();
    assert_eq!(text_of(&saved.bytes), template.text());
    assert_eq!(sniff(&saved.bytes), Some(Variant::Template));
}

/// An edit and a change of kind in one save: the move, the generator and the kind, and a template stays a template through an edit.
pub(super) fn an_edit_and_a_kind_change_in_one_save(template: &Flat) {
    let mut o = open_bytes(template.bytes());
    move_by(&mut o.doc, 0, 2, 1.0, 0.0);
    let as_template = save(&o.doc, &o.bytes, &o.index).unwrap();
    assert_eq!(sniff(&as_template.bytes), Some(Variant::Template));
    let as_drawing = save_as(&o.doc, &o.bytes, &o.index, Variant::Drawing).unwrap();
    assert!(as_drawing.edited && sniff(&as_drawing.bytes) == Some(Variant::Drawing));
    assert_eq!(
        text_of(&as_drawing.bytes).replace(&format!("office:mimetype=\"{MIME}\""), &format!("office:mimetype=\"{MIME}-template\"")),
        text_of(&as_template.bytes)
    );
    second_save_is_no_edit_as(&o.doc, &as_drawing, Variant::Drawing);
}

/// A root that says nothing, or says something this crate does not know, is given the kind asked for, even when the model is not edited.
pub(super) fn a_root_without_or_with_an_unknown_media_type_is_given_the_kind_asked(drawing: &Flat) {
    for (what, root) in [
        ("no media type", drawing.root.replace(&format!(" office:mimetype=\"{MIME}\""), "")),
        ("a flat-xml media type", drawing.root.replace(MIME, &format!("{MIME}-flat-xml"))),
    ] {
        let mut odd = drawing.clone();
        odd.root = root;
        let o = open_bytes(odd.bytes());
        for asked in [Variant::Drawing, Variant::Template] {
            let saved = save_as(&o.doc, &o.bytes, &o.index, asked).unwrap();
            assert!(!saved.edited, "{what}");
            assert_eq!(sniff(&saved.bytes), Some(asked), "{what}: asking states the kind");
            assert_eq!(read(&saved.bytes, &Limits::default()).unwrap().1.warned("mimetype_irregular"), 0, "{what}");
        }
        // Not asked: the file as it is.
        assert_eq!(save(&o.doc, &o.bytes, &o.index).unwrap().bytes, o.bytes, "{what}");
    }
}

/// The attribute is written under a prefix the root binds to the office namespace: the root's own, else another it declares; with none, refused in words.
pub(super) fn office_namespace_and_root_without_media_type(drawing: &Flat) -> (&'static str, String) {
    let office = "urn:oasis:names:tc:opendocument:xmlns:office:1.0";
    let no_mime = drawing.root.replace(&format!(" office:mimetype=\"{MIME}\""), "");
    (office, no_mime)
}

/// The root's own prefix, `o`, with the media type left out.
pub(super) fn own_prefix_with_the_media_type_left_out(drawing: &Flat, office: &str, no_mime: &str) {
    let own = bare_root(drawing, no_mime.replacen("<office:document", &format!("<o:document xmlns:o=\"{office}\""), 1), "</o:document>");
    let o = open_bytes(own);
    let saved = save_as(&o.doc, &o.bytes, &o.index, Variant::Template).unwrap();
    assert!(text_of(&saved.bytes).contains(&format!("o:mimetype=\"{MIME}-template\"")), "{}", text_of(&saved.bytes));
    assert_eq!(sniff(&saved.bytes), Some(Variant::Template));
}

/// The default namespace on the root and another prefix declared on it: written under that.
pub(super) fn default_namespace_and_another_prefix(drawing: &Flat, office: &str, no_mime: &str) {
    let default =
        bare_root(drawing, no_mime.replacen("<office:document", &format!("<document xmlns=\"{office}\" xmlns:oo=\"{office}\""), 1), "</document>");
    let o = open_bytes(default);
    let saved = save_as(&o.doc, &o.bytes, &o.index, Variant::Template).unwrap();
    assert_eq!(sniff(&saved.bytes), Some(Variant::Template));
}

/// No prefix at all for the attribute: refused in words, and the model is not touched.
pub(super) fn no_prefix_is_refused_in_words_and_the_model_is_not_touched(drawing: &Flat, office: &str) {
    let none = bare_root(drawing, format!("<document xmlns=\"{office}\" xmlns:style=\"urn:oasis:names:tc:opendocument:xmlns:style:1.0\" xmlns:text=\"urn:oasis:names:tc:opendocument:xmlns:text:1.0\" xmlns:draw=\"urn:oasis:names:tc:opendocument:xmlns:drawing:1.0\" xmlns:svg=\"urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0\" xmlns:fo=\"urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0\">"), "</document>")
        .into_iter()
        .collect::<Vec<u8>>();
    let none = text_of(&none).replace("<office:", "<").replace("</office:", "</").into_bytes();
    if let Ok(o) = std::panic::catch_unwind(|| open_bytes(none)) {
        let err = save_as(&o.doc, &o.bytes, &o.index, Variant::Template).expect_err("no prefix to write the attribute under");
        assert_eq!(err.class(), "write_media_type");
    }
}

fn bare_root(drawing: &Flat, root: String, close: &str) -> Vec<u8> {
    let mut flat = drawing.clone();
    flat.meta = String::new();
    let text = flat.text().replacen(&flat.root, &root, 1).replace("</office:document>", close);
    text.into_bytes()
}
