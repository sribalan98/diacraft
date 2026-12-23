//! Style sheets whose sections stand in another order than the reader of an `.odg` puts them in (item 6): the style's own markup says its `Paragraph` section and DiaCraft's
//! document file a gradient, and a drawing of a VSDX file may hold the gradient first.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, Links, Row, Section, Sheet, Style, Value};
use diacraft_odg::package::Package;
use diacraft_odg::{Limits, WriteOptions, read, write_with};

use crate::write::model::document::model_write::blank;
use crate::write::plan::write_core::{open_bytes, real};

fn constant(text: &str) -> Cell {
    Cell::constant(Value::from_text(text))
}

/// A gradient section of one stop.
fn gradient(name: &str) -> Arc<Section> {
    let mut section = Section::new(name, None);
    section.append_row(Row::indexed(0, None, vec![("GradientStopColor", constant("1")), ("GradientStopPosition", constant("0"))]));
    Arc::new(section)
}

/// A paragraph section of one row, set to the side `align`.
fn paragraph(align: &str) -> Arc<Section> {
    let mut section = Section::new("Paragraph", None);
    let cells = vec![("IndFirst", constant("0")), ("SpLine", constant("-1.2")), ("HorzAlign", constant(align))];
    section.append_row(Row::indexed(0, None, cells));
    Arc::new(section)
}

fn give(doc: &mut Document, place: usize, sections: Vec<Arc<Section>>) {
    let style = Arc::make_mut(doc.styles.get_mut(place).unwrap());
    Arc::make_mut(&mut style.sheet).sections = sections;
}

/// A drawing of a root style and one after it, both with the sections `sections`.
fn drawing(sections: &[Arc<Section>]) -> Document {
    let mut doc = blank(2);
    let sheet = Sheet { links: Links { line: Some(0), fill: Some(0), text: Some(0) }, ..Sheet::default() };
    doc.styles.push(Arc::new(Style { id: 1, name: Some("Box".into()), name_u: Some("Box".into()), sheet: Arc::new(sheet), ..Style::default() }));
    give(&mut doc, 0, sections.to_vec());
    give(&mut doc, 1, sections.to_vec());
    doc
}

fn saved(doc: &Document) -> Vec<u8> {
    write_with(doc, None, &WriteOptions::default()).unwrap_or_else(|e| panic!("not saved: {e}")).bytes
}

fn same_styles(back: &Document, wanted: &Document, what: &str) {
    for at in 0..2 {
        assert_eq!(back.styles.get(at).unwrap().sheet, wanted.styles.get(at).unwrap().sheet, "{what}: style sheet {at}");
    }
}

/// DiaCraft's document file in the package `bytes`.
fn document_file(bytes: &[u8]) -> String {
    let package = Package::read(bytes, &Limits::default()).unwrap();
    String::from_utf8(package.part("DiaCraft/document.xml").unwrap().to_vec()).unwrap()
}

/// Each order of a gradient of lines, one of fills and the paragraph is read back as it was, in the root style and in one after it. The entry says it only where the reader would put them in another.
#[test]
fn the_sections_of_a_style_are_read_back_in_their_order() {
    let (line, fill, text) = (gradient("LineGradient"), gradient("FillGradient"), paragraph("1"));
    for (sections, says) in [
        (vec![Arc::clone(&fill), Arc::clone(&text)], true),
        (vec![Arc::clone(&line), Arc::clone(&text)], true),
        (vec![Arc::clone(&line), Arc::clone(&text), Arc::clone(&fill)], true),
        (vec![Arc::clone(&fill), Arc::clone(&line), Arc::clone(&text)], true),
        (vec![Arc::clone(&text), Arc::clone(&fill), Arc::clone(&line)], false),
        (vec![Arc::clone(&line), Arc::clone(&fill)], false),
    ] {
        let doc = drawing(&sections);
        let bytes = saved(&doc);
        same_styles(&read(&bytes, &Limits::default()).unwrap().0, &doc, "read back");
        assert_eq!(document_file(&bytes).contains(" order=\""), says, "{:?}", sections.iter().map(|s| s.name.as_str()).collect::<Vec<_>>());
    }
}

/// The order stays through a save of the drawing read again, a save with no change, and saves after a shape and after the paragraph of the root style changed.
#[test]
fn the_order_of_a_styles_sections_stays_when_the_drawing_is_saved_again() {
    let doc = drawing(&[gradient("LineGradient"), paragraph("1"), gradient("FillGradient")]);
    let opened = open_bytes(saved(&doc));
    same_styles(&opened.doc, &doc, "read back");
    same_styles(&read(&saved(&opened.doc), &Limits::default()).unwrap().0, &doc, "written again from the model read");
    let untouched = real(&opened.doc, &opened.bytes, &opened.index).unwrap();
    assert!(!untouched.edited && untouched.bytes == opened.bytes, "a save with no change is no edit");
    let mut moved = opened.doc.clone();
    let shape = Arc::make_mut(Arc::make_mut(moved.pages.get_mut(0).unwrap()).shapes.get_mut(0).unwrap());
    Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new("PinX"), constant("2.5").with_unit("IN"));
    let after = real(&moved, &opened.bytes, &opened.index).unwrap();
    assert!(after.edited, "the shape moved");
    same_styles(&read(&after.bytes, &Limits::default()).unwrap().0, &doc, "after an edit of a shape");
    let mut set = opened.doc.clone();
    give(&mut set, 1, vec![gradient("LineGradient"), paragraph("2"), gradient("FillGradient")]);
    let after = real(&set, &opened.bytes, &opened.index).unwrap();
    assert!(after.edited, "the paragraph changed");
    same_styles(&read(&after.bytes, &Limits::default()).unwrap().0, &set, "after an edit of the paragraph");
}
