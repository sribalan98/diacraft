//! The line break that ends a text in a file of another program, and in one that DiaCraft saves into: the empty paragraph a file has at the end of a text stays the file's, and a
//! line break DiaCraft puts there is in DiaCraft's data (`diacraft:text-end`).

use diacraft_doc::TextPart;

use diacraft_odg::{Limits, WriteOptions, read, write_with};

use crate::support::drawing::Drawing;
use crate::write::plan::write_core::{Open, open, open_bytes, part, real};
use crate::write::text::write_runs::{chars, chars_of, set_parts, shape, show, the_shape};

/// Whether DiaCraft's data says that a text ends in a line break.
const MARK: &str = r#"text-end="lf""#;

const STYLES: &str = r#"<style:style style:name="P1" style:family="paragraph"><style:paragraph-properties fo:text-align="center"/></style:style>"#;

fn drawing(inner: &str) -> Drawing {
    Drawing::a4().auto(STYLES).page(&shape("x", "1cm", inner))
}

/// The markup of the shape's text in `content.xml`, and whether the part has the mark.
fn text_of(bytes: &[u8]) -> (String, bool) {
    let content = part(bytes, "content.xml");
    let page = &content[content.find("<draw:custom-shape").unwrap()..];
    let (from, to) = (page.find("<text:p").unwrap_or_default(), page.find("<draw:enhanced-geometry").unwrap());
    (page[from.min(to)..to].replace("<text:p></text:p>", "<text:p/>"), content.contains(MARK))
}

/// The file saved with the text `typed`, opened again: it reads as it was typed, and a save with no change leaves it.
fn typed(o: &mut Open, parts: Vec<TextPart>, words: &str) -> Open {
    set_parts(o, parts);
    let saved = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("{words:?}: {e}"));
    let back = open_bytes(saved.bytes);
    assert_eq!(chars_of(the_shape(&back.doc)), words);
    let again = real(&back.doc, &back.bytes, &back.index).unwrap();
    assert!(!again.edited && again.bytes == back.bytes, "{words:?}: a save with no change leaves the file");
    back
}

/// The empty paragraph at the end of a text of another program is a line that its author sees: an edit of the text leaves it where it is, and it goes with its line break.
#[test]
fn the_empty_last_paragraph_of_another_program_stays_in_the_file() {
    let mut o = open(&drawing("<text:p>made words</text:p><text:p/>"));
    assert_eq!(chars_of(the_shape(&o.doc)), "made words\n");
    let mut o = typed(&mut o, vec![chars("other words\n")], "other words\n");
    assert_eq!(text_of(&o.bytes), ("<text:p>other words</text:p><text:p/>".to_owned(), false));
    let mut o = typed(&mut o, vec![chars("other words")], "other words");
    assert_eq!(text_of(&o.bytes), ("<text:p>other words</text:p>".to_owned(), false));
    // The line break typed now is DiaCraft's, and has no paragraph.
    let o = typed(&mut o, vec![chars("other words\n")], "other words\n");
    assert_eq!(text_of(&o.bytes), ("<text:p>other words</text:p>".to_owned(), true));
}

/// A line break typed at the end of a text of another program, a second one, and both taken away again.
#[test]
fn line_breaks_typed_at_the_end_of_a_text_are_written_as_the_lines_they_show() {
    let mut o = open(&drawing("<text:p>made words</text:p>"));
    for (words, markup, marked) in [
        ("made words\n", "<text:p>made words</text:p>", true),
        ("made words\n\n", "<text:p>made words</text:p><text:p/>", true),
        ("made\nwords\n", "<text:p>made</text:p><text:p>words</text:p>", true),
        ("made\nwords", "<text:p>made</text:p><text:p>words</text:p>", false),
        ("made\n", "<text:p>made</text:p>", true),
        ("made", "<text:p>made</text:p>", false),
        ("\n", "<text:p/><text:p/>", false),
        ("made\n", "<text:p>made</text:p>", true),
    ] {
        o = typed(&mut o, vec![chars(words)], words);
        assert_eq!(text_of(&o.bytes), (markup.to_owned(), marked), "{words:?}");
    }
}

/// A line after the last line break that has a look of its own is written as a paragraph, since the file has no other place for its look.
#[test]
fn a_last_line_with_a_look_of_its_own_keeps_its_paragraph() {
    let mut o = open(&drawing(r#"<text:p text:style-name="P1">made words</text:p><text:p>more</text:p>"#));
    let before = show(the_shape(&o.doc));
    assert_eq!(before, "<pp0>made words\n<pp1>more");
    let o = typed(&mut o, vec![TextPart::Pp(0), chars("made words\n"), TextPart::Pp(1)], "made words\n");
    let (markup, marked) = text_of(&o.bytes);
    assert!(markup.starts_with(r#"<text:p text:style-name="P1">made words</text:p><text:p"#) && !marked, "{markup}");
}

/// The drawing of a file saved as another file holds what the file held: an empty last paragraph of its own, and a line break in DiaCraft's data.
#[test]
fn a_new_file_of_the_same_drawing_says_the_line_break_where_the_first_did() {
    let shown = open(&drawing("<text:p>made words</text:p><text:p/>"));
    let mut o = open(&drawing("<text:p>made words</text:p>"));
    let ours = typed(&mut o, vec![chars("made words\n")], "made words\n");
    for (file, paragraphs, marked) in [(&shown, 2, false), (&ours, 1, true)] {
        let written = write_with(&file.doc, None, &WriteOptions::default()).unwrap_or_else(|e| panic!("{e}"));
        let content = part(&written.bytes, "content.xml");
        assert_eq!((content.matches("<text:p").count(), content.contains(MARK)), (paragraphs, marked), "{content}");
        let (back, _) = read(&written.bytes, &Limits::default()).unwrap();
        assert_eq!(chars_of(the_shape(&back)), "made words\n");
    }
}

/// A mark that is not the one DiaCraft writes says nothing, and so does one on a text whose characters are others.
#[test]
fn only_the_mark_that_diacraft_writes_beside_the_words_it_wrote_is_read() {
    let mut o = open(&drawing("<text:p>made words</text:p>"));
    let ours = typed(&mut o, vec![chars("made words\n")], "made words\n");
    let content = part(&ours.bytes, "content.xml");
    let read_with = |from: &str, to: &str| {
        assert!(content.contains(from), "{from} in {content}");
        let bytes = crate::write::styles::style_ids::replace_part(&ours.bytes, "content.xml", &content.replace(from, to));
        chars_of(the_shape(&open_bytes(bytes).doc))
    };
    assert_eq!(read_with(MARK, r#"text-end="cr""#), "made words");
    assert_eq!(read_with(">made words<", ">their words<"), "their words");
}
