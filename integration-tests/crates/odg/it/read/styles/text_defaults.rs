//! **What a text that says no size and no alignment is in another program, and in DiaCraft that reads it.**
//!
//! * LibreOffice draws text that says no size at 18 points where DiaCraft's root says 12, and takes no size from the default graphic style or from a shape's own style (measured in headless
//!   26.8.3.1), but it takes one from a span. A new shape whose text states no size on a row it is on has the characters of each paragraph in a span of one style that says the root's size, shared by every
//!   such text of the save; the reader holds that size as written and makes no row of it, so the model read back is the model saved.
//! * A text of a file whose default styles say no alignment is drawn left by LibreOffice, so the root read from it aligns left; a file that says its root's alignment on the default graphic style (the files
//!   DiaCraft writes) reads back as written.

use std::sync::Arc;

use diacraft_doc::{CellAddr, Document, Lookup, Row, RowKey, Section, Shape, Text, TextPart};
use diacraft_odg::{OriginalPackage, WriteOptions, write_with};

use crate::support::drawing::Drawing;
use crate::write::plan::write_core::{custom, open, open_bytes, part};
use crate::write::shapes::write_groups::cell;
use crate::write::shapes::write_new::{push_shape, rectangle};

fn words(text: &str) -> Arc<Text> {
    Arc::new(Text { parts: vec![TextPart::Chars(Arc::from(text))], ..Text::default() })
}

/// A rectangle with `text`, holding no `Character` row.
fn said(id: u32, name: &str, text: &str) -> Shape {
    let mut shape = rectangle(id, name, (2.0 * f64::from(id), 3.0, 3.0, 1.5));
    shape.text = Some(words(text));
    // A shape of a drawing follows the root's text look, as the engine's copy of a new shape does.
    Arc::make_mut(&mut shape.sheet).links = diacraft_doc::Links { line: Some(0), fill: Some(0), text: Some(0) };
    shape
}

/// The `draw:custom-shape` elements of `content`, each with its text.
fn shapes_of(content: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut rest = content;
    while let Some(at) = rest.find("<draw:custom-shape") {
        let tail = &rest[at..];
        let end = tail.find("</draw:custom-shape>").map_or(tail.len(), |e| e + "</draw:custom-shape>".len());
        out.push(&tail[..end]);
        rest = &tail[end..];
    }
    out
}

/// The style names the `text:span` elements of `element` name.
fn span_styles(element: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut rest = element;
    while let Some(at) = rest.find("<text:span ") {
        let tail = &rest[at..];
        let Some(name) = tail.find("text:style-name=\"").map(|k| &tail[k + "text:style-name=\"".len()..]) else { break };
        out.push(name.split('"').next().unwrap_or_default().to_owned());
        rest = &tail[1..];
    }
    out
}

/// The definition of the automatic style `name` in `content`.
fn style_def<'c>(content: &'c str, name: &str) -> &'c str {
    let from = content.find(&format!("style:name=\"{name}\"")).unwrap_or_else(|| panic!("no style {name}: {content}"));
    let tail = &content[from..];
    &tail[..tail.find("</style:style>").map_or(tail.len(), |e| e + "</style:style>".len())]
}

fn saved(doc: &Document) -> Vec<u8> {
    write_with(doc, None, &WriteOptions::default()).unwrap_or_else(|e| panic!("not saved: {e}")).bytes
}

fn named<'d>(doc: &'d Document, name: &str) -> &'d Shape {
    doc.pages.get(0).and_then(|p| p.shapes.iter().find(|s| s.name_u.as_deref() == Some(name))).unwrap_or_else(|| panic!("no shape {name}"))
}

fn text_of(shape: &Shape) -> String {
    shape
        .text
        .as_ref()
        .map(|t| t.parts.iter().filter_map(|p| if let TextPart::Chars(c) = p { Some(c.to_string()) } else { None }).collect::<String>())
        .unwrap_or_default()
}

fn has_character_row(shape: &Shape) -> bool {
    shape.sheet.sections.iter().any(|s| s.name.as_str() == "Character" && !s.rows.is_empty())
}

/// New shapes whose text says no size have it in one span of one style that says the root's size, shared; the file read again holds the words and no row of the size.
#[test]
fn a_new_text_that_says_no_size_is_written_with_the_roots_size_in_one_shared_style() {
    let mut o = open(&Drawing::a4().page(&custom("s1", "1cm")));
    for (id, words) in [(11, "One"), (12, "Two\nlines"), (13, "Three")] {
        push_shape(&mut o.doc, said(id, &format!("R{id}"), words));
    }
    let bytes = saved(&o.doc);
    let content = part(&bytes, "content.xml");
    let shapes: Vec<&str> = shapes_of(&content).into_iter().filter(|s| s.contains("R1")).collect();
    assert_eq!(shapes.len(), 3, "{content}");
    let names: Vec<Vec<String>> = shapes.iter().map(|s| span_styles(s)).collect();
    assert_eq!(names[0].len(), 1, "one span for the paragraph of the first: {}", shapes[0]);
    assert_eq!(names[1].len(), 2, "one span for each paragraph of the second: {}", shapes[1]);
    assert!(names.iter().flatten().all(|n| *n == names[0][0]), "one style for every text: {names:?}");
    let style = style_def(&content, &names[0][0]);
    assert!(style.contains("style:family=\"text\""), "{style}");
    assert!(style.contains("fo:font-size=\"12pt\""), "the root's size, 12 points: {style}");
    assert!(style.contains("diacraft:default-size=\"true\""), "the size is marked as no row's: {style}");
    assert_eq!(content.matches("style:family=\"text\"").count(), 1, "no other text style is made: {content}");
    // The words and the shapes are what they were, and the reader makes no row of the size.
    let back = open_bytes(bytes);
    for (id, words) in [(11, "One"), (12, "Two\nlines"), (13, "Three")] {
        let shape = named(&back.doc, &format!("R{id}"));
        assert_eq!(text_of(shape).replace('\n', ""), words.replace('\n', ""), "the words of {id}");
        assert!(!has_character_row(shape), "the shape {id} holds no Character row: the size is no row's");
    }
}

/// A text whose rows all state a size is written as it was: no span of the default size is added.
#[test]
fn a_text_that_states_its_size_is_written_as_it_was() {
    let mut o = open(&Drawing::a4().page(&custom("s1", "1cm")));
    let mut shape = said(21, "Sized", "Big words");
    let sheet = Arc::make_mut(&mut shape.sheet);
    let mut section = Section::new("Character", None);
    let mut row = Row { ix: Some(0), ..Row::default() };
    row.cells.insert(diacraft_doc::CellName::new("Size"), cell(None, 0.25));
    section.rows.push(Arc::new(row));
    sheet.sections.push(Arc::new(section));
    push_shape(&mut o.doc, shape);
    let content = part(&saved(&o.doc), "content.xml");
    assert!(!content.contains("default-size"), "no size is said that the text did not need said: {content}");
    let shapes: Vec<&str> = shapes_of(&content).into_iter().filter(|s| s.contains("Sized") || s.contains("Big words")).collect();
    assert_eq!(shapes.len(), 1, "{content}");
    let spans = span_styles(shapes[0]);
    assert_eq!(spans.len(), 1, "the one span its row makes: {}", shapes[0]);
    assert!(style_def(&content, &spans[0]).contains("fo:font-size=\"18pt\""), "its own size, 18 points: {content}");
}

/// A save into an opened file writes the size for the new shape and leaves the file's shapes as they are.
#[test]
fn a_new_shape_in_an_opened_file_says_its_size_and_the_files_shapes_are_untouched() {
    let drawing = Drawing::a4().page(&format!(
        "{}<draw:custom-shape draw:name=\"Words\" svg:x=\"6cm\" svg:y=\"3cm\" svg:width=\"4cm\" svg:height=\"2.5cm\"><text:p>Left alone</text:p><draw:enhanced-geometry svg:viewBox=\"0 0 21600 21600\" draw:type=\"rectangle\"/></draw:custom-shape>",
        custom("s1", "1cm")
    ));
    let mut o = open(&drawing);
    push_shape(&mut o.doc, said(31, "Fresh", "Fresh words"));
    let written = write_with(&o.doc, Some(&OriginalPackage { bytes: &o.bytes, index: &o.index }), &WriteOptions::default()).expect("saved");
    let content = part(&written.bytes, "content.xml");
    let shapes = shapes_of(&content);
    let fresh = shapes.iter().find(|s| s.contains("Fresh words")).expect("the new shape");
    assert_eq!(span_styles(fresh).len(), 1, "{fresh}");
    let old = shapes.iter().find(|s| s.contains("Left alone")).expect("the file's shape");
    assert!(span_styles(old).is_empty(), "the file's own text is as it was: {old}");
    assert_eq!(content.matches("diacraft:default-size").count(), 1, "one shared style: {content}");
}

/// A shape the file held, written again as a new file, keeps its text as the file had it: another program's text is drawn as it draws it.
#[test]
fn a_shape_read_from_a_file_keeps_its_text_as_the_file_had_it() {
    let drawing = Drawing::a4().page(
        "<draw:custom-shape draw:name=\"Words\" svg:x=\"6cm\" svg:y=\"3cm\" svg:width=\"4cm\" svg:height=\"2.5cm\"><text:p>As read</text:p><draw:enhanced-geometry svg:viewBox=\"0 0 21600 21600\" draw:type=\"rectangle\"/></draw:custom-shape>",
    );
    let o = open(&drawing);
    let content = part(&saved(&o.doc), "content.xml");
    assert!(!content.contains("default-size"), "no size is added to a text of another program: {content}");
}

/// The size is held only when DiaCraft marks it: a span style of another program that says 12 points makes the row it always made.
#[test]
fn a_size_without_the_mark_is_a_row_and_a_size_with_it_is_not() {
    let styled = |mark: &str| {
        let drawing = Drawing::a4()
            .auto(&format!(
                "<style:style style:name=\"T9\" style:family=\"text\"><style:text-properties fo:font-size=\"12pt\"{mark}/></style:style>"
            ))
            .page(
                "<draw:custom-shape draw:name=\"Words\" svg:x=\"6cm\" svg:y=\"3cm\" svg:width=\"4cm\" svg:height=\"2.5cm\"><text:p><text:span text:style-name=\"T9\">Twelve</text:span></text:p><draw:enhanced-geometry svg:viewBox=\"0 0 21600 21600\" draw:type=\"rectangle\"/></draw:custom-shape>",
            );
        let (doc, _) = drawing.read();
        let shape = doc.pages.get(0).and_then(|p| p.shapes.get(0).cloned()).expect("the shape");
        has_character_row(&shape)
    };
    assert!(styled(""), "another program's 12 points is the size of a run");
    assert!(!styled(" diacraft:default-size=\"true\""), "DiaCraft's mark: the size is no row's");
}

/// The root's paragraph alignment as the root holds it.
fn root_alignment(doc: &Document) -> Option<f64> {
    match doc.style(0)?.sheet.lookup(&CellAddr::in_row("Paragraph", None, RowKey::Ix(0), "HorzAlign")) {
        Lookup::Found(cell) => cell.value.as_ref()?.number(),
        _ => None,
    }
}

/// A file whose default styles say no alignment reads with a root that aligns left, as the program that wrote it draws such a paragraph; one that says centre reads centred.
#[test]
fn a_file_whose_default_styles_say_no_alignment_reads_left_and_one_that_says_centre_reads_centred() {
    let shape = "<draw:custom-shape draw:name=\"Words\" svg:x=\"6cm\" svg:y=\"3cm\" svg:width=\"4cm\" svg:height=\"2.5cm\"><text:p>Words</text:p><draw:enhanced-geometry svg:viewBox=\"0 0 21600 21600\" draw:type=\"rectangle\"/></draw:custom-shape>";
    let none = Drawing::a4().page(shape);
    assert_eq!(root_alignment(&none.read().0), Some(0.0), "no alignment said: left");
    let other = Drawing::a4()
        .common("<style:default-style style:family=\"graphic\"><style:text-properties fo:font-size=\"18pt\"/></style:default-style>")
        .page(shape);
    assert_eq!(root_alignment(&other.read().0), Some(0.0), "a default style that says no alignment: left");
    let centre = Drawing::a4()
        .common("<style:default-style style:family=\"graphic\"><style:paragraph-properties fo:text-align=\"center\"/></style:default-style>")
        .page(shape);
    assert_eq!(root_alignment(&centre.read().0), Some(1.0), "the default style says centre");
    let right = Drawing::a4()
        .common("<style:default-style style:family=\"graphic\"><style:paragraph-properties fo:text-align=\"end\"/></style:default-style>")
        .page(shape);
    assert_eq!(root_alignment(&right.read().0), Some(2.0), "the default style says right");
}

/// A new package says its root's alignment, so it reads back as written.
#[test]
fn a_new_package_reads_back_the_roots_alignment() {
    let back = open_bytes(saved(&Document::new_blank()));
    assert_eq!(root_alignment(&Document::new_blank()), Some(1.0), "DiaCraft's own root centres");
    assert_eq!(root_alignment(&back.doc), Some(1.0), "and reads back centred from the file it wrote");
}
