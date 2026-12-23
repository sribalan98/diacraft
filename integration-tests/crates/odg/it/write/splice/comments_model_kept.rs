//! A page that holds a comment the model took and an annotation the model could not hold (kept in the page's own markup: `read/document/comments.rs`, "What is not read, and stays where it
//! is") is written by the model writer, `write_with(doc, None, ..)`, which is the writer of a Save As `.odg` of a drawing opened from a flat `.fodg` or a `.diacraft` file. The kept
//! annotation stays where it is and the comment is written from the model (`comments_write.rs`: "an annotation the model cannot hold exactly stays where it is").

use diacraft_odg::{Limits, WriteOptions, read, write_with};

use crate::support::drawing::Drawing;
use crate::write::plan::write_core::{custom, part};

/// A comment the model holds: an author, a date and a plain paragraph.
const TAKEN: &str = r#"<office:annotation svg:x="5cm" svg:y="2cm" svg:width="4cm" svg:height="2cm"><dc:creator>Ann</dc:creator><dc:date>2026-01-02T03:04:05</dc:date><text:p>plain</text:p></office:annotation>"#;

/// An annotation whose paragraph holds a span: more than a comment of the model holds, so it stays in the page's markup.
const KEPT: &str = r#"<office:annotation><dc:creator>Bob</dc:creator><text:p><text:span>styled</text:span></text:p></office:annotation>"#;

/// The model writer's bytes of a drawing of one page holding `annotations`, read from a package.
fn written_from_the_model(annotations: &str) -> Result<Vec<u8>, String> {
    let drawing = Drawing::a4().page(&format!("{}{annotations}", custom("s1", "1cm")));
    let (doc, _) = drawing.read();
    write_with(&doc, None, &WriteOptions::default()).map(|w| w.bytes).map_err(|e| e.to_string())
}

/// The controls: each kind alone is written.
#[test]
fn a_page_of_one_kind_of_annotation_is_written_from_the_model() {
    for (what, annotations) in [("a comment", TAKEN), ("a kept annotation", KEPT)] {
        let bytes = written_from_the_model(annotations).unwrap_or_else(|e| panic!("{what}: {e}"));
        let (back, _) = read(&bytes, &Limits::default()).unwrap();
        assert_eq!(back.comments.len(), usize::from(annotations == TAKEN), "{what}");
    }
}

/// Both on one page. Red: the save is refused, "the file on record is not the one this drawing was opened from: the part holds other annotations than the file was read with"
/// (`write::comments::prepare`: the page the model writer made holds the kept annotation, and the edit it was given counts none), though no file was on record at all.
#[test]
fn a_page_with_a_comment_and_a_kept_annotation_is_written_from_the_model() {
    let bytes = written_from_the_model(&format!("{TAKEN}{KEPT}")).unwrap_or_else(|e| panic!("the drawing is written: {e}"));
    let (back, _) = read(&bytes, &Limits::default()).unwrap();
    assert_eq!(back.comments.len(), 1, "the comment comes back");
    assert!(part(&bytes, "content.xml").contains("styled"), "the kept annotation stays in the page");
}
