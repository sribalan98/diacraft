//! Automatic styles that repeat the name of a style before them come back from a visit through `.diacraft` under the name they had (no style is renamed). A
//! reference finds the first style of a name, so a repeat stands after every style the save makes, and the look of the drawing is the first's.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, Value};
use diacraft_odg::{Limits, WriteOptions, read, write_with};

use crate::support::drawing::{Drawing, cell, shape};
use crate::write::model::shapes_as_read::visit_styles::{GR1, assert_same, part, rect, source_of, through_codec, visit};

/// A graphic style `name` filled with `colour`.
fn filled(name: &str, colour: &str) -> String {
    format!(
        r#"<style:style style:name="{name}" style:family="graphic"><style:graphic-properties draw:fill="solid" draw:fill-color="{colour}"/></style:style>"#
    )
}

fn fill_of(doc: &Document, at: usize) -> String {
    cell(shape(doc, 0, at), "FillForegnd").and_then(|cell| cell.value.as_ref()).map(|value| value.text().to_owned()).unwrap_or_default()
}

#[test]
fn every_repeat_of_a_name_comes_back_in_the_order_the_file_has_them() {
    let drawing = Drawing::a4().auto(GR1).auto(&filled("gr1", "#ff0000")).auto(&filled("gr1", "#00ff00")).page(&rect("gr1"));
    let content = part(&assert_same("two repeats", &drawing), "content.xml");
    let places = ["#336699", "#ff0000", "#00ff00"].map(|colour| content.find(colour).unwrap_or_else(|| panic!("no {colour}: {content}")));
    assert!(places.is_sorted(), "{content}");
}

/// The repeats of a name go after the styles of the shapes, whatever the place the file had them in, and the names of the other styles are as they were.
#[test]
fn a_repeat_leaves_every_shape_on_the_style_its_name_found() {
    let drawing =
        Drawing::a4().auto(GR1).auto(&filled("gr1", "#ff0000")).auto(&filled("gr1_2", "#00ff00")).page(&format!("{}{}", rect("gr1"), rect("gr1_2")));
    let source = source_of(&drawing);
    let (written, _) = visit(&source).unwrap();
    let (was, now) = (read(&source, &Limits::default()).unwrap().0, read(&written, &Limits::default()).unwrap().0);
    assert_eq!([fill_of(&now, 0), fill_of(&now, 1)], [fill_of(&was, 0), fill_of(&was, 1)]);
    let content = part(&written, "content.xml");
    assert_eq!(content.matches(r#"style:name="gr1""#).count(), 2, "{content}");
    assert_eq!(content.matches(r#"style:name="gr1_2""#).count(), 1, "{content}");
    let (again, found) = visit(&written).unwrap();
    assert!(found.is_empty() && again == written, "a second visit is the same bytes: {found:?}");
}

#[test]
fn the_repeats_of_a_paragraph_style_and_of_a_text_style_come_back() {
    let styles = concat!(
        r##"<style:style style:name="P1" style:family="paragraph"><style:paragraph-properties fo:text-align="center"/></style:style>"##,
        r##"<style:style style:name="T1" style:family="text"><style:text-properties fo:color="#ff0000"/></style:style>"##,
        r##"<style:style style:name="P1" style:family="paragraph"><style:paragraph-properties fo:text-align="end"/></style:style>"##,
        r##"<style:style style:name="T1" style:family="text"><style:text-properties fo:color="#00ff00"/></style:style>"##
    );
    let text = r#"<draw:rect svg:x="1cm" svg:y="1cm" svg:width="6cm" svg:height="3cm"><text:p text:style-name="P1">a <text:span text:style-name="T1">quay</text:span></text:p></draw:rect>"#;
    let source = source_of(&Drawing::a4().auto(styles).page(text));
    let (written, _) = visit(&source).unwrap();
    let content = part(&written, "content.xml");
    for name in ["P1", "T1"] {
        assert_eq!(content.matches(&format!(r#"style:name="{name}""#)).count(), 2, "{content}");
    }
    let place = |what: &str| content.find(what).unwrap_or_else(|| panic!("no {what}: {content}"));
    assert!(
        place("\"center\"") < place("\"end\"") && place("#ff0000") < place("#00ff00"),
        "the first of a name is the one the text found: {content}"
    );
}

#[test]
fn a_repeat_among_the_automatic_styles_of_styles_xml_comes_back_there() {
    let mut drawing = Drawing::a4().auto(GR1).page(&rect("gr1"));
    drawing.styles_auto.push_str(&filled("gr8", "#0000ff"));
    drawing.styles_auto.push_str(&filled("gr8", "#ff00ff"));
    let written = assert_same("a repeat in styles.xml", &drawing);
    assert_eq!(part(&written, "styles.xml").matches(r#"style:name="gr8""#).count(), 2);
    assert!(!part(&written, "content.xml").contains("gr8"), "not in the other part");
}

/// The first style of the name goes with an edit of the shape that had it, and the shape finds the style of its own.
#[test]
fn an_edited_shape_does_not_take_the_look_of_a_repeat() {
    let drawing = Drawing::a4().auto(GR1).auto(&filled("gr1", "#ff0000")).page(&rect("gr1"));
    let (doc, _) = read(&source_of(&drawing), &Limits::default()).unwrap();
    let mut doc = through_codec(&doc);
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    let edited = Arc::make_mut(page.shapes.get_mut(0).unwrap());
    Arc::make_mut(&mut edited.sheet).set_cell(&CellAddr::direct("FillForegnd"), Cell::constant(Value::from_text("#123456"))).unwrap();
    let written = write_with(&doc, None, &WriteOptions::default()).unwrap().bytes;
    let content = part(&written, "content.xml");
    assert!(content.contains("#123456") && content.contains("#ff0000"), "{content}");
    assert_eq!(fill_of(&read(&written, &Limits::default()).unwrap().0, 0), "#123456");
}
