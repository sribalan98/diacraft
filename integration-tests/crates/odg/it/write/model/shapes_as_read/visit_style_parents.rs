//! The parent of an automatic paragraph or text style comes back from a visit through `.diacraft`: the style written names it again
//! and states no more than the file's did, while the row of its paragraph or run is as it was read. Where the parent can no longer say it (a cell of the row changed, the style sheet is gone from the
//! drawing), what it gave is written as the style's own.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, RowKey, Shape, SharedVec, Value};
use diacraft_odg::{Limits, WriteOptions, read, write_with};

use crate::support::drawing::{Drawing, num, row_cell, shape};
use crate::write::model::shapes_as_read::visit_styles::{assert_same, part, source_of, through_codec};

/// A common paragraph style and a common text style that state more than size: what their children have from them.
const PARENTS: &str = concat!(
    r##"<style:style style:name="Lead" style:family="paragraph"><style:paragraph-properties fo:text-align="center" fo:margin-left="1cm" fo:line-height="150%"/>"##,
    r##"<style:text-properties fo:font-size="30pt" fo:font-weight="bold" fo:color="#aa0000"/></style:style>"##,
    r##"<style:style style:name="Loud" style:family="text"><style:text-properties fo:font-size="26pt" fo:font-weight="bold" fo:color="#0000aa"/></style:style>"##
);

/// A paragraph of `P1`, and beneath it a paragraph with a run of `T1`.
const PAGE: &str = concat!(
    r#"<draw:rect svg:x="1cm" svg:y="1cm" svg:width="6cm" svg:height="3cm"><text:p text:style-name="P1">Berth</text:p></draw:rect>"#,
    r#"<draw:rect svg:x="1cm" svg:y="6cm" svg:width="6cm" svg:height="3cm"><text:p>a <text:span text:style-name="T1">quay</text:span></text:p></draw:rect>"#
);

/// A graphic common style and a paragraph common style.
const FRAME_AND_LEAD: &str = concat!(
    r##"<style:style style:name="Frame" style:family="graphic"><style:graphic-properties draw:fill="solid" draw:fill-color="#ddeeff"/></style:style>"##,
    r##"<style:style style:name="Lead" style:family="paragraph"><style:text-properties fo:font-size="30pt"/></style:style>"##
);

/// The automatic styles `gr1` on `Frame` and `P1` on `Lead`, each with its parent alone.
const ON_BOTH: &str = concat!(
    r#"<style:style style:name="gr1" style:family="graphic" style:parent-style-name="Frame"/>"#,
    r#"<style:style style:name="P1" style:family="paragraph" style:parent-style-name="Lead"/>"#
);

/// A paragraph style of `attrs` and a text style of `text`, on the two parents.
fn children(attrs: &str, text: &str) -> String {
    format!(
        concat!(
            r#"<style:style style:name="P1" style:family="paragraph" style:parent-style-name="Lead">{attrs}</style:style>"#,
            r#"<style:style style:name="T1" style:family="text" style:parent-style-name="Loud">{text}</style:style>"#
        ),
        attrs = attrs,
        text = text
    )
}

fn drawing() -> Drawing {
    let own = children(r#"<style:paragraph-properties fo:margin-top="0.2cm"/>"#, r#"<style:text-properties fo:font-style="italic"/>"#);
    Drawing::a4().common(PARENTS).auto(&own).page(PAGE)
}

/// The size in points and the style bits of the text of `P1`, then of the run of `T1`.
fn looks(doc: &Document) -> [(f64, f64); 2] {
    [(0, 0), (1, 1)].map(|(at, ix)| {
        let cell = |name: &str| num(row_cell(shape(doc, 0, at), "Character", None, ix, name));
        ((cell("Size") * 72.0).round(), cell("Style"))
    })
}

fn written(doc: &Document) -> Vec<u8> {
    write_with(doc, None, &WriteOptions::default()).unwrap_or_else(|e| panic!("{e}")).bytes
}

fn set_row_cell(doc: &mut Document, at: usize, section: &str, ix: u32, name: &str, value: &str) {
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    let shape = Arc::make_mut(page.shapes.get_mut(at).unwrap());
    let addr = CellAddr::in_row(section, None, RowKey::Ix(ix), name);
    Arc::make_mut(&mut shape.sheet).set_cell(&addr, Cell::constant(Value::from_text(value))).unwrap();
}

#[test]
fn a_paragraph_style_and_a_text_style_name_their_parents_again_and_state_no_more_than_they_did() {
    assert_same("styles that state something of their own", &drawing());
}

#[test]
fn a_style_that_holds_nothing_but_its_parent_comes_back() {
    let drawing = Drawing::a4().common(PARENTS).auto(&children("", "")).page(PAGE);
    let content = part(&assert_same("styles of a parent alone", &drawing), "content.xml");
    assert_eq!(content.matches("style:parent-style-name").count(), 2, "{content}");
}

/// A master page's text is written into `styles.xml`, whose own common styles its paragraphs name.
#[test]
fn the_text_of_a_master_page_keeps_the_common_style_it_names() {
    let mut drawing = drawing();
    drawing.masters = drawing.masters.replace(
        r#"style:page-layout-name="PM1"/>"#,
        concat!(
            r#"style:page-layout-name="PM1" style:display-name="Default"><draw:rect svg:x="9cm" svg:y="1cm" svg:width="6cm" svg:height="3cm"><text:p text:style-name="Lead">Harbour <text:span text:style-name="Loud">wall</text:span></text:p>"#,
            r#"</draw:rect></style:master-page>"#
        ),
    );
    let styles = part(&assert_same("a master page on a common style", &drawing), "styles.xml");
    assert!(styles.contains(r#"<text:p text:style-name="Lead">"#) && styles.contains(r#"<text:span text:style-name="Loud">"#), "{styles}");
}

#[test]
fn what_a_parent_gave_is_the_styles_own_once_a_cell_of_the_row_changed() {
    let (doc, _) = read(&source_of(&drawing()), &Limits::default()).unwrap();
    let mut doc = through_codec(&doc);
    let was = looks(&doc);
    assert_eq!(was, [(30.0, 1.0), (26.0, 3.0)], "the text as it is read: bold from the parents, and italic from the text style");
    set_row_cell(&mut doc, 0, "Paragraph", 0, "HorzAlign", "2");
    set_row_cell(&mut doc, 1, "Character", 1, "Color", "#00aa00");
    let (back, _) = read(&written(&doc), &Limits::default()).unwrap();
    assert_eq!(looks(&back), was, "the sizes and the weights the parents gave");
    let paragraph = |name: &str| num(row_cell(shape(&back, 0, 0), "Paragraph", None, 0, name));
    assert_eq!(paragraph("HorzAlign"), 2.0, "the edit");
    assert!(
        (paragraph("IndLeft") - 1.0 / 2.54).abs() < 1e-6 && (paragraph("SpLine") + 1.5).abs() < 1e-6,
        "the indent and the line height of the parent"
    );
}

/// The style sheet `Lead` and the kept style `Loud` are gone from the drawing: the text looks as it did, and no style of the file names a parent the file does not hold.
#[test]
fn what_a_parent_gave_is_written_when_the_drawing_no_longer_holds_the_parent() {
    let (doc, _) = read(&source_of(&drawing()), &Limits::default()).unwrap();
    let mut doc = through_codec(&doc);
    let was = looks(&doc);
    let left: Vec<_> = doc.styles.iter().filter(|style| style.name.as_deref() != Some("Lead")).cloned().collect();
    assert_eq!(left.len() + 1, doc.styles.len());
    doc.styles = SharedVec::from_vec(left);
    doc.ext.make_mut().odf.styles.retain(|kept| &*kept.name != "Loud");
    let bytes = written(&doc);
    assert_eq!(looks(&read(&bytes, &Limits::default()).unwrap().0), was);
    let content = part(&bytes, "content.xml");
    assert!(!content.contains("parent-style-name"), "{content}");
}

// ---- a graphic parent and a paragraph parent of two names -------------------------------------------------------------------------------------------------------

/// A shape of each kind on `gr1` and `P1`; then one whose text style is the common `Lead` itself, and one with no graphic style of its own.
fn shapes_on_both() -> Vec<String> {
    let styles = r#"draw:style-name="gr1" draw:text-style-name="P1""#;
    let text = "<text:p>Berth</text:p>";
    let at = |x: u32| format!(r#"svg:x="{x}cm" svg:y="3cm" svg:width="4cm" svg:height="2cm""#);
    vec![
        format!("<draw:rect {styles} {}>{text}</draw:rect>", at(1)),
        format!(
            r#"<draw:custom-shape {styles} {}>{text}<draw:enhanced-geometry svg:viewBox="0 0 21600 21600" draw:type="non-primitive" draw:enhanced-path="M 0 21600 L 21600 21600 21600 0 0 0 Z N"/></draw:custom-shape>"#,
            at(6)
        ),
        format!(r#"<draw:line {styles} svg:x1="1cm" svg:y1="8cm" svg:x2="9cm" svg:y2="9cm">{text}</draw:line>"#),
        format!(r#"<draw:connector {styles} svg:x1="1cm" svg:y1="10cm" svg:x2="9cm" svg:y2="12cm">{text}</draw:connector>"#),
        format!(r#"<draw:frame {styles} {}><draw:text-box>{text}</draw:text-box></draw:frame>"#, at(11)),
        format!(r#"<draw:rect draw:style-name="gr1" draw:text-style-name="Lead" {}>{text}</draw:rect>"#, at(16)),
        format!(r#"<draw:rect draw:text-style-name="P1" {}>{text}</draw:rect>"#, at(21)),
    ]
}

/// The names of the style sheets the shape's line, fill and text links name.
fn linked_names(doc: &Document, shape: &Shape) -> [Option<String>; 3] {
    let links = shape.sheet.links;
    [links.line, links.fill, links.text].map(|id| doc.styles.iter().find(|s| Some(s.id) == id).and_then(|s| s.name_u.as_deref().map(str::to_owned)))
}

fn all_links(doc: &Document) -> Vec<[Option<String>; 3]> {
    doc.pages.get(0).unwrap().shapes.iter().map(|shape| linked_names(doc, shape)).collect()
}

/// A drawing from another program may give a shape a graphic style and a paragraph style with common parents of two names: the save of the model writes each style with its
/// own parent, and the file reads with the links the first file gave.
#[test]
fn a_shape_whose_graphic_and_paragraph_styles_have_parents_of_two_names_is_written_with_each() {
    for (at, shape) in shapes_on_both().into_iter().enumerate() {
        let drawing = Drawing::a4().common(FRAME_AND_LEAD).auto(ON_BOTH).page(&shape);
        let (doc, _) = read(&source_of(&drawing), &Limits::default()).unwrap();
        let was = all_links(&doc);
        assert_eq!(was[0][2].as_deref(), Some("Lead"), "shape {at}: the text is on the paragraph style: {was:?}");
        let bytes = written(&through_codec(&doc));
        let content = part(&bytes, "content.xml");
        assert_eq!(all_links(&read(&bytes, &Limits::default()).unwrap().0), was, "shape {at}: {content}");
        let again = written(&through_codec(&read(&bytes, &Limits::default()).unwrap().0));
        assert_eq!(all_links(&read(&again, &Limits::default()).unwrap().0), was, "shape {at}, second visit");
    }
}

#[test]
fn shapes_of_every_kind_on_one_page_keep_both_parents() {
    let drawing = Drawing::a4().common(FRAME_AND_LEAD).auto(ON_BOTH).page(&shapes_on_both().concat());
    let (doc, _) = read(&source_of(&drawing), &Limits::default()).unwrap();
    let was = all_links(&doc);
    let bytes = written(&through_codec(&doc));
    assert_eq!(all_links(&read(&bytes, &Limits::default()).unwrap().0), was, "{}", part(&bytes, "content.xml"));
}
