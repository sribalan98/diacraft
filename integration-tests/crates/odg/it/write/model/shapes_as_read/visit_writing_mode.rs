//! The writing mode a style states for its paragraphs comes back from a visit through `.diacraft` as the file spelled it. `Flags` of the paragraph's row
//! says which side a line begins at, and no cell of a paragraph says a vertical mode, a short form (`lr`) or that the style states what its style sheet gives.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, RowKey, Value};
use diacraft_odg::{Limits, WriteOptions, read, write_with};

use crate::support::drawing::{Drawing, num, row_cell, shape};
use crate::write::model::shapes_as_read::visit_styles::{CARRIED, assert_same, part, source_of, through_codec, visit};

/// Every value ODF 1.4 lists for the attribute (Part 3 §20.404).
const MODES: [&str; 8] = ["lr-tb", "rl-tb", "tb-rl", "tb-lr", "lr", "rl", "tb", "page"];

const WORDS: &str = "<text:p>quay</text:p>";

fn paragraphs(mode: &str) -> String {
    format!(r#"<style:paragraph-properties style:writing-mode="{mode}"/>"#)
}

fn style(name: &str, family: &str, parent: &str, body: &str) -> String {
    format!(r#"<style:style style:name="{name}" style:family="{family}"{parent}>{body}</style:style>"#)
}

fn rect(attributes: &str, text: &str) -> String {
    format!(r#"<draw:rect {attributes} svg:x="2cm" svg:y="3cm" svg:width="4cm" svg:height="2cm">{text}</draw:rect>"#)
}

/// A shape on the graphic style `gr1` for each of `texts`, which it holds.
fn on_the_graphic_style(mode: &str, texts: &[&str]) -> Drawing {
    let shapes: String = texts.iter().map(|text| rect(r#"draw:style-name="gr1""#, text)).collect();
    Drawing::a4().auto(&style("gr1", "graphic", "", &paragraphs(mode))).page(&shapes)
}

fn flags(doc: &Document, at: usize) -> f64 {
    num(row_cell(shape(doc, 0, at), "Paragraph", None, 0, "Flags"))
}

/// A shape with no characters whose lines begin at the right has a row of its own, which goes with the shape as DiaCraft's data in the same style.
#[test]
fn every_writing_mode_of_the_paragraphs_of_a_graphic_style_comes_back() {
    for mode in MODES {
        for text in [WORDS, ""] {
            let (written, found) = visit(&source_of(&on_the_graphic_style(mode, &[text]))).unwrap();
            let carried: &[&str] = if text.is_empty() && mode.starts_with("rl") { &CARRIED } else { &[] };
            assert_eq!(found, carried, "{mode} {text}");
            let content = part(&written, "content.xml");
            assert!(content.contains(&paragraphs(mode)) && content.contains(r#"draw:style-name="gr1""#), "{mode} {text}: {content}");
            assert_eq!(visit(&written).unwrap().0, written, "{mode} {text}: a second visit is the same bytes");
        }
    }
}

#[test]
fn every_writing_mode_of_a_paragraph_style_comes_back() {
    for mode in MODES {
        let text = r#"<text:p text:style-name="P1">quay</text:p>"#;
        assert_same(mode, &Drawing::a4().auto(&style("P1", "paragraph", "", &paragraphs(mode))).page(&rect("", text)));
    }
}

#[test]
fn every_writing_mode_of_the_paragraphs_of_a_common_style_comes_back() {
    for mode in MODES {
        let parent = r#" style:parent-style-name="Quay""#;
        let drawing = Drawing::a4()
            .common(&style("Quay", "graphic", "", &paragraphs(mode)))
            .common(&style("Wall", "paragraph", "", &paragraphs(mode)))
            .auto(&style("gr1", "graphic", parent, ""))
            .page(&rect(r#"draw:style-name="gr1""#, r#"<text:p text:style-name="Wall">quay</text:p>"#));
        assert_same(mode, &drawing);
    }
}

/// What a style states again of what its style sheet gives is in no cell of the shape, and the style of the file still says it.
#[test]
fn a_graphic_style_that_states_what_its_style_sheet_gives_comes_back() {
    let stated = concat!(
        r#"<style:paragraph-properties fo:text-align="center" fo:margin-left="1cm" style:writing-mode="rl-tb"/>"#,
        r##"<style:text-properties fo:font-size="14pt" fo:font-weight="bold" fo:color="#336699"/>"##
    );
    for text in ["", "<text:p>quay</text:p>"] {
        let drawing = Drawing::a4()
            .common(&style("Quay", "graphic", "", stated))
            .auto(&style("gr1", "graphic", r#" style:parent-style-name="Quay""#, stated))
            .page(&rect(r#"draw:style-name="gr1""#, text));
        assert_same(text, &drawing);
    }
}

/// A last line's alignment that the cells have no place for: `HorzAlign` says it of a justified text alone.
#[test]
fn the_alignment_of_a_last_line_comes_back() {
    for (align, last) in [("center", "justify"), ("justify", "center"), ("justify", "start"), ("justify", "justify"), ("start", "end")] {
        let body = format!(r#"<style:paragraph-properties fo:text-align="{align}" fo:text-align-last="{last}"/>"#);
        let shapes =
            format!("{}{}", rect(r#"draw:style-name="gr1""#, "<text:p>quay</text:p>"), rect("", r#"<text:p text:style-name="P1">wall</text:p>"#));
        let styles = format!("{}{}", style("gr1", "graphic", "", &body), style("P1", "paragraph", "", &body));
        assert_same(&format!("{align} and {last}"), &Drawing::a4().auto(&styles).page(&shapes));
    }
}

#[test]
fn a_writing_mode_that_is_neither_left_nor_right_is_counted() {
    let kept = |mode: &str| on_the_graphic_style(mode, &["", WORDS]).read().1.kept("property_value");
    for mode in ["lr-tb", "lr", "rl-tb", "rl"] {
        assert_eq!(kept(mode), 0, "{mode}");
    }
    for mode in ["tb-rl", "tb-lr", "tb", "page", "sideways"] {
        assert!(kept(mode) > 0, "{mode}");
    }
}

/// The direction set in DiaCraft is the one written, for a shape with no text and for one with text.
#[test]
fn a_direction_set_after_the_read_is_written_over_the_mode_the_style_stated() {
    for mode in ["lr-tb", "tb-rl"] {
        let (doc, _) = read(&source_of(&on_the_graphic_style(mode, &["", WORDS])), &Limits::default()).unwrap();
        let mut doc = through_codec(&doc);
        for at in [0, 1] {
            let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
            let edited = Arc::make_mut(page.shapes.get_mut(at).unwrap());
            let addr = CellAddr::in_row("Paragraph", None, RowKey::Ix(0), "Flags");
            Arc::make_mut(&mut edited.sheet).set_cell(&addr, Cell::constant(Value::from_text("1"))).unwrap();
        }
        let bytes = write_with(&doc, None, &WriteOptions::default()).unwrap().bytes;
        let (back, _) = read(&bytes, &Limits::default()).unwrap();
        assert_eq!([flags(&back, 0), flags(&back, 1)], [1.0, 1.0], "{mode}: {}", part(&bytes, "content.xml"));
    }
}

/// A style sheet given to the shape after the read says the direction now: the mode the style of the file stated is not written over it.
#[test]
fn a_style_sheet_given_after_the_read_says_the_direction() {
    let drawing = Drawing::a4()
        .common(&style("Right", "graphic", "", &paragraphs("rl-tb")))
        .auto(&style("gr1", "graphic", "", &paragraphs("lr-tb")))
        .page(&rect(r#"draw:style-name="gr1""#, ""));
    let (mut doc, _) = read(&source_of(&drawing), &Limits::default()).unwrap();
    let right = doc.styles.iter().find(|style| style.name.as_deref() == Some("Right")).map(|style| style.id).expect("the style sheet");
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    let restyled = Arc::make_mut(page.shapes.get_mut(0).unwrap());
    let sheet = Arc::make_mut(&mut restyled.sheet);
    (sheet.links.line, sheet.links.fill, sheet.links.text) = (Some(right), Some(right), Some(right));
    let bytes = write_with(&doc, None, &WriteOptions::default()).unwrap().bytes;
    let content = part(&bytes, "content.xml");
    assert!(!content.contains("lr-tb"), "{content}");
}
