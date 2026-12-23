//! What stands beside the paragraphs of a text comes back from a visit through `.diacraft` at its place (`docs/diacraft-format.md` 3.15): the attributes and the
//! other children of a text box, the other children of a shape's element, of a list, of a list item and of a field.

use std::sync::Arc;

use diacraft_doc::{Document, Text, TextPart, read_here};
use diacraft_odg::{Limits, SaveNote, WriteOptions, Written, read, write_with};

use crate::support::drawing::{Drawing, odf_text, shape};
use crate::write::model::shapes_as_read::visit_styles::{assert_same, part, source_of, through_codec};
use crate::write::plan::write_core::{open, real};

const SECTION: &str = r#"<text:section text:name="S1"><text:p>Moor</text:p></text:section>"#;

/// An element and an attribute of another program's.
const MARK: &str = r#"<ex:mark ex:depth="7"/>"#;

/// The drawing with one page of `shapes`, with the prefix `ex` bound to another program's namespace.
fn drawing(shapes: &str) -> Drawing {
    let mut drawing = Drawing::a4();
    drawing.ns.push_str(r#" xmlns:ex="urn:example:harbour""#);
    drawing
        .auto(r#"<style:style style:name="P1" style:family="paragraph"><style:paragraph-properties fo:text-align="center"/></style:style>"#)
        .page(shapes)
}

/// A frame whose text box has the attributes `attrs` and holds `inside`.
fn boxed(attrs: &str, inside: &str) -> String {
    format!(r#"<draw:frame svg:x="1cm" svg:y="1cm" svg:width="7cm" svg:height="4cm"><draw:text-box{attrs}>{inside}</draw:text-box></draw:frame>"#)
}

fn rect(inside: &str) -> String {
    format!(r#"<draw:rect svg:x="1cm" svg:y="1cm" svg:width="7cm" svg:height="4cm">{inside}</draw:rect>"#)
}

/// The model of `drawing` as a `.diacraft` file gives it.
fn held(drawing: &Drawing) -> Document {
    through_codec(&read(&source_of(drawing), &Limits::default()).unwrap().0)
}

/// Gives the first shape the text `words`, as typed over the text it had.
fn type_words(doc: &mut Document, words: &str) {
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    let shape = Arc::make_mut(page.shapes.get_mut(0).unwrap());
    let mut text = shape.text.as_deref().cloned().unwrap_or_else(Text::default);
    text.parts = vec![TextPart::Chars(Arc::from(words))];
    shape.text = Some(Arc::new(text));
}

fn saved(doc: &Document) -> Written {
    write_with(doc, None, &WriteOptions::default()).unwrap_or_else(|e| panic!("refused: {e}"))
}

/// The characters of the first shape of what a read of `bytes` gives.
fn words_of(bytes: &[u8]) -> String {
    let (doc, _) = read(bytes, &Limits::default()).unwrap();
    let parts = shape(&doc, 0, 0).text.as_deref().map(|text| text.parts.clone()).unwrap_or_default();
    parts.iter().filter_map(|p| if let TextPart::Chars(chars) = p { Some(chars.to_string()) } else { None }).collect()
}

fn left_out(written: &Written) -> usize {
    written.notes.iter().map(|note| if let SaveNote::NewShapeUnwritten { attributes, elements, .. } = note { attributes + elements } else { 0 }).sum()
}

#[test]
fn everything_a_text_box_holds_comes_back_at_its_place() {
    let table = r#"<table:table table:name="T"><table:table-column/><table:table-row><table:table-cell><text:p>x</text:p></table:table-cell></table:table-row></table:table>"#;
    let attrs = r#" fo:min-height="2cm" draw:corner-radius="0.2cm" ex:tide="high""#;
    for (what, attrs, inside) in [
        ("attributes", attrs, "<text:p>Berth</text:p>".to_owned()),
        ("a section before the text", "", format!("{SECTION}<text:p>Berth</text:p>")),
        ("a section between two paragraphs", "", format!("<text:p>Berth</text:p>{SECTION}<text:p>Crane</text:p>")),
        ("a table after a heading", "", format!(r#"<text:h text:outline-level="1">Berth</text:h>{table}<text:p>Crane</text:p>"#)),
        ("many", attrs, format!("{MARK}{SECTION}<text:p>Berth</text:p>{table}{MARK}<text:p>Crane</text:p>{MARK}")),
    ] {
        let written = assert_same(what, &drawing(&boxed(attrs, &inside)));
        let content = part(&written, "content.xml");
        assert!(content.contains(&inside) || inside.contains("text:h"), "{what}: {content}");
    }
}

#[test]
fn a_text_box_with_no_characters_comes_back_with_all_it_holds() {
    for (what, attrs, inside) in [
        ("attributes", r#" fo:min-height="2cm" ex:tide="low""#, "<text:p/>"),
        ("a paragraph on a style", "", r#"<text:p text:style-name="P1"/>"#),
        ("a section and no paragraph", "", SECTION),
        ("a paragraph that holds a bookmark", "", r#"<text:p><text:bookmark text:name="b"/></text:p>"#),
        ("an empty list and a section", "", r#"<text:list><text:list-item><text:p/></text:list-item></text:list><text:section text:name="S1"/>"#),
    ] {
        let written = assert_same(what, &drawing(&boxed(attrs, inside)));
        let content = part(&written, "content.xml");
        assert!(content.contains(&format!("<draw:text-box{attrs}>{inside}</draw:text-box>")), "{what}: {content}");
    }
}

/// A section, or another program's element, among the paragraphs of a shape's own element stays among them.
#[test]
fn what_stands_among_the_paragraphs_of_a_shape_keeps_its_place() {
    for (what, inside) in [
        ("before the text", format!("{SECTION}<text:p>Berth</text:p>")),
        ("between two paragraphs", format!("<text:p>Berth</text:p>{SECTION}<text:p>Crane</text:p>")),
        ("each side of each", format!("{SECTION}<text:p>Berth</text:p>{SECTION}{MARK}<text:p>Crane</text:p>")),
        ("a list with no paragraph", "<text:p>Berth</text:p><text:list><text:list-item/></text:list><text:p>Crane</text:p>".to_owned()),
    ] {
        let written = assert_same(what, &drawing(&rect(&inside)));
        let content = part(&written, "content.xml");
        assert!(content.contains(&inside), "{what}: {content}");
    }
}

/// The words of a text that has a section before it are written over its own paragraph, in the file it was read from, and the section is as it was.
#[test]
fn words_typed_beside_a_section_are_not_written_in_the_section() {
    for (what, shape) in [
        ("a box", boxed("", &format!("{SECTION}<text:p>Berth</text:p>"))),
        ("a shape", rect(&format!("{SECTION}<text:p>Berth</text:p>"))),
        ("a list item", rect(&format!("<text:list><text:list-item>{SECTION}<text:p>Berth</text:p></text:list-item></text:list>"))),
    ] {
        let mut file = open(&drawing(&shape));
        type_words(&mut file.doc, "Quay");
        let written = real(&file.doc, &file.bytes, &file.index).unwrap_or_else(|e| panic!("{what}: {e}"));
        let content = part(&written.bytes, "content.xml");
        assert!(content.contains(SECTION) && content.contains("Quay") && !content.contains("Berth"), "{what}: {content}");
        assert_eq!(words_of(&written.bytes), "Quay", "{what}");
    }
}

/// The report of a read counts each, and what the model holds of it is on the text.
#[test]
fn the_report_counts_what_a_text_box_holds_beside_its_paragraphs() {
    let source = source_of(&drawing(&boxed(r#" ex:tide="high""#, &format!("<text:p>Berth</text:p>{SECTION}<text:p>Crane</text:p>{MARK}"))));
    let (doc, report) = read(&source, &Limits::default()).unwrap();
    assert_eq!(report.kept.get("text_box_child"), Some(&2), "{:?}", report.kept);
    let kept = odf_text(shape(&doc, 0, 0));
    assert_eq!(kept.raw.get("ex:tide"), Some("high"));
    assert_eq!(kept.kept.iter().map(|placed| placed.after).collect::<Vec<_>>(), [1, 2]);
}

/// Words typed over a text stand where it stood, in the box with its attributes and beside the section it holds.
#[test]
fn the_box_of_a_text_typed_over_keeps_what_it_holds() {
    let mut doc = held(&drawing(&boxed(r#" ex:tide="high""#, &format!("<text:p>Berth</text:p>{SECTION}"))));
    type_words(&mut doc, "Quay");
    let written = saved(&doc);
    let content = part(&written.bytes, "content.xml");
    let inside = content.split("<draw:text-box").nth(1).and_then(|rest| rest.split("</draw:text-box>").next()).unwrap_or_default();
    assert!(inside.contains("Quay") && inside.contains(SECTION) && inside.starts_with(r#" ex:tide="high""#), "{content}");
    assert!(!content.contains("Berth"));
    assert_eq!(words_of(&written.bytes), "Quay");
}

/// The empty paragraph of an empty text is what the words replace: it is not written beside them, where it would be a paragraph more.
#[test]
fn words_typed_into_an_empty_text_take_the_place_of_its_empty_paragraph() {
    for (what, shape) in [
        ("a box", boxed(r#" ex:tide="low""#, &format!(r#"<text:p text:style-name="P1"/>{SECTION}"#))),
        ("a shape", rect(r#"<text:p text:style-name="P1"/>"#)),
    ] {
        let mut doc = held(&drawing(&shape));
        type_words(&mut doc, "Quay");
        let written = saved(&doc);
        assert_eq!(words_of(&written.bytes), "Quay", "{what}: {}", part(&written.bytes, "content.xml"));
        if what == "a box" {
            let content = part(&written.bytes, "content.xml");
            assert!(content.contains(r#"<draw:text-box ex:tide="low""#) && content.contains(SECTION), "{content}");
        }
        assert_eq!(left_out(&written), 0, "{what}");
    }
}

/// Words that are taken out leave the box and what it holds beside them.
#[test]
fn a_box_whose_words_are_taken_out_keeps_its_section() {
    let mut doc = held(&drawing(&boxed(r#" ex:tide="high""#, &format!("<text:p>Berth</text:p>{SECTION}"))));
    type_words(&mut doc, "");
    let written = saved(&doc);
    let content = part(&written.bytes, "content.xml");
    assert!(content.contains(r#"<draw:text-box ex:tide="high""#) && content.contains(SECTION), "{content}");
    assert!(!content.contains("Berth") && words_of(&written.bytes).is_empty(), "{content}");
}

/// A list, its items and a list in an item each keep what they hold beside their paragraphs, before, between and after them; and an item or a list that holds no paragraph stands where it stood.
#[test]
fn what_stands_in_a_list_beside_its_paragraphs_keeps_its_place() {
    let item = |inside: &str| format!("<text:list-item>{inside}</text:list-item>");
    let (a, b) = ("<text:p>Berth</text:p>", "<text:p>Crane</text:p>");
    for (what, inside) in [
        ("in the list", format!("{MARK}{}{MARK}{}{MARK}", item(a), item(b))),
        ("in an item", item(&format!("{MARK}{a}{MARK}{b}<text:soft-page-break/>"))),
        ("an item with no paragraph", format!("{}<text:list-item/>{}", item(a), item(b))),
        ("an item with none first and last", format!("<text:list-item/>{}{}", item(a), item(MARK))),
        ("in a list in an item", item(&format!("{a}<text:list>{MARK}{}{MARK}</text:list>{MARK}", item(&format!("{MARK}{b}{MARK}"))))),
        ("an empty list in an item", item(&format!("{a}<text:list/>{b}"))),
        ("a list header", format!("<text:list-header>{a}</text:list-header>{MARK}{}", item(b))),
    ] {
        let list = format!("<text:list>{inside}</text:list>");
        let written = assert_same(what, &drawing(&rect(&list)));
        let content = part(&written, "content.xml");
        assert!(content.contains(&list), "{what}: {content}");
    }
}

/// A count in a `.diacraft` file that is past the children that hold a paragraph stands for all of them: the child comes after the last, and what is held after it keeps its order.
#[test]
fn a_count_past_the_items_of_a_list_puts_a_child_after_the_last_of_them() {
    let list = |between: &str, after: &str| {
        let item = |words: &str| format!("<text:list-item><text:p>{words}</text:p></text:list-item>");
        format!("<text:list>{}{between}{}{after}</text:list>", item("Berth"), item("Crane"))
    };
    let second = "<ex:second/>";
    let mut doc = held(&drawing(&rect(&list(MARK, second))));
    for count in [2, 1_000_000_000, usize::MAX] {
        let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
        let shape = Arc::make_mut(page.shapes.get_mut(0).unwrap());
        let text = Arc::make_mut(shape.text.as_mut().unwrap());
        let level = text.ext.make_mut().odf.paragraphs.get_mut(0).unwrap().levels.get_mut(0).unwrap();
        *Arc::make_mut(level.list.as_mut().unwrap()).children.get_mut(0).unwrap() = read_here(count);
        let content = part(&saved(&through_codec(&doc)).bytes, "content.xml");
        assert!(content.contains(&list("", &format!("{MARK}{second}"))), "{count}: {content}");
    }
}

/// A field and white space that hold an element, or have an attribute the text does not read, come back whole.
#[test]
fn what_a_field_and_white_space_hold_comes_back_in_them() {
    for (what, inside) in [
        ("a date", format!(r#"<text:date text:date-value="2026-10-31">31{MARK}</text:date>"#)),
        ("a page number", format!(r#"<text:page-number text:select-page="current">{MARK}1</text:page-number>"#)),
        ("spaces", r#"a<text:s text:c="3" ex:tide="high"/>b"#.to_owned()),
        ("a tab", r#"a<text:tab text:tab-ref="1"/>b"#.to_owned()),
        ("a line break", r#"a<text:line-break ex:tide="low"/>b"#.to_owned()),
    ] {
        let paragraph = format!("<text:p>{inside}</text:p>");
        let written = assert_same(what, &drawing(&rect(&paragraph)));
        let content = part(&written, "content.xml");
        // An element that holds nothing is written with an end tag or without one.
        let content = ["text:s", "text:tab", "text:line-break"].iter().fold(content, |text, name| text.replace(&format!("></{name}>"), "/>"));
        assert!(content.contains(&paragraph), "{what}: {content}");
    }
}
