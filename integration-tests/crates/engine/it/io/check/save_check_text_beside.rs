//! The after-save check and what a drawing's text holds beside its characters: the attributes of a text box, what stands among the paragraphs, what a list holds beside its paragraphs, and the
//! automatic styles of the two parts of an `.odg`. A visit that keeps them names nothing, and one that lost them is named, also where the writer moves what a text box holds.

use std::sync::Arc;

use diacraft_doc::{Document, Kept, RawAttrs, RawElement, RawNode, Shape, Text};
use diacraft_engine::Session;
use diacraft_engine::check::{self, Class};
use serde_json::{Value, json};

use crate::io::check::save_check_misses::{leg, named};
use crate::support::native_common::{Dir, opened};
use crate::support::odg_build::{DRAWING, Drawing, id_of, package, rect, rect_on};

const SECTION: &str = r#"<text:section text:name="Quay"><text:p>in the section</text:p></text:section>"#;

/// A text frame whose box has attributes and one paragraph, and nothing else.
const BOXED: &str = r#"<draw:frame draw:name="Notice" svg:x="2cm" svg:y="2cm" svg:width="6cm" svg:height="4cm"><draw:text-box fo:min-height="3cm" ext:owner="harbour"><text:p>first</text:p></draw:text-box></draw:frame>"#;

/// A text frame whose box has an attribute, a section between its paragraphs, and a list that holds an element of another program.
fn frame_with_beside() -> String {
    let list = r#"<text:list><text:list-item><ext:note ext:kind="tide"/><text:p>high water</text:p></text:list-item></text:list>"#;
    format!(
        r#"<draw:frame draw:name="Notice" svg:x="2cm" svg:y="2cm" svg:width="6cm" svg:height="4cm"><draw:text-box fo:min-height="3cm" ext:owner="harbour"><text:p>first</text:p>{SECTION}<text:p>second</text:p>{list}</draw:text-box></draw:frame>"#
    )
}

/// The visit of `source` through `.diacraft`: what the save of `c.odg` named, and the directory that holds `a.odg`, `b.diacraft` and `c.odg`.
fn visit(source: &[u8]) -> (Vec<String>, Dir) {
    let dir = Dir::new();
    dir.write("a.odg", source);
    let first = leg(&dir, "a.odg", "b.diacraft");
    assert_eq!(named(&first), Vec::<String>::new(), "the save as .diacraft");
    let second = leg(&dir, "b.diacraft", "c.odg");
    (named(&second), dir)
}

fn first_shape(doc: &mut Document) -> &mut Shape {
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    Arc::make_mut(page.shapes.get_mut(0).unwrap())
}

fn first_text(doc: &mut Document) -> &mut Text {
    Arc::make_mut(first_shape(doc).text.as_mut().unwrap())
}

/// The classes the save of `from` as `d.odg` names, with the drawing read back changed by `tamper`.
fn named_tampered(dir: &Dir, from: &str, tamper: impl FnMut(&mut Document) + 'static) -> Vec<String> {
    named(&check::seams::with_tamper(tamper, || leg(dir, from, "d.odg")))
}

/// The classes the save of `b.diacraft` as `d.odg` names, with `lose` taken from the first text of the drawing read back.
fn named_without(dir: &Dir, lose: fn(&mut Text)) -> Vec<String> {
    named_tampered(dir, "b.diacraft", move |doc: &mut Document| lose(first_text(doc)))
}

/// The classes the save of `f.diacraft` as `d.odg` names, with `lose` taken from the markup the first shape of the drawing read back keeps.
fn named_without_on_the_shape(dir: &Dir, lose: fn(&mut Kept)) -> Vec<String> {
    named_tampered(dir, "f.diacraft", move |doc: &mut Document| lose(&mut first_shape(doc).ext.make_mut().odf.kept))
}

/// `b.diacraft` with `command` run on the shape called `name`, with the parameters `params` makes of its id: what the save of `e.odg` said, and the session that saved it, which left
/// `f.diacraft` as well.
fn edited(dir: &Dir, name: &str, command: &str, params: impl FnOnce(u32) -> Value) -> (Value, Session) {
    let mut session = opened(&dir.path("b.diacraft"));
    let id = id_of(session.document().unwrap(), 0, name);
    session.execute(command, &params(id)).unwrap();
    session.execute("file.save_as", &json!({ "path": dir.path("f.diacraft") })).unwrap();
    let said = session.execute("file.save_as", &json!({ "path": dir.path("e.odg") })).unwrap();
    (said, session)
}

/// What the save of `e.odg` named, and where the file read back differs from the drawing, for a failure's words.
fn differences(dir: &Dir, said: &Value, session: &Session) -> (Vec<String>, Vec<String>) {
    let back = opened(&dir.path("e.odg"));
    (named(said), check::explain(session.document().unwrap(), back.document().unwrap()))
}

#[test]
fn what_a_text_holds_beside_its_characters_is_asked_for_in_the_file() {
    let (found, dir) = visit(&Drawing::new().page(&frame_with_beside()).bytes());
    assert_eq!(found, Vec::<String>::new(), "a visit that keeps it");
    let attribute = named_without(&dir, |text| text.ext.make_mut().odf.kept.raw = diacraft_doc::RawAttrs::default());
    assert_eq!(attribute, vec![Class::KeptData.id().to_owned()], "the attributes of the text box");
    let section = named_without(&dir, |text| text.ext.make_mut().odf.kept.kept = diacraft_doc::Passthrough::new());
    assert_eq!(section, vec![Class::KeptData.id().to_owned()], "the section");
}

#[test]
fn what_a_list_holds_beside_its_paragraphs_is_asked_for_in_the_file() {
    let (found, dir) = visit(&Drawing::new().page(&frame_with_beside()).bytes());
    assert_eq!(found, Vec::<String>::new(), "a visit that keeps it");
    let note = named_without(&dir, |text| {
        let levels = text.ext.make_mut().odf.paragraphs.iter_mut().flat_map(|para| para.levels.iter_mut());
        for item in levels.filter_map(|level| level.item.as_mut()) {
            Arc::make_mut(item).children.clear();
        }
    });
    assert_eq!(note, vec![Class::TextFormatting.id().to_owned()]);
}

/// Each part holds an automatic style `P9`, over a common one: the writer may give either a name of its own, so neither is looked for by its name.
#[test]
fn an_automatic_style_of_a_master_page_is_no_style_sheet_the_file_lost() {
    let style = |tide: &str| {
        format!(
            r#"<style:style style:name="P9" style:family="paragraph" style:parent-style-name="Quay"><style:text-properties ext:tide="{tide}"/></style:style>"#
        )
    };
    let words = |text: &str| rect("A", (2.0, 2.0, 4.0, 2.0), "").replace("<text:p/>", &format!(r#"<text:p text:style-name="P9">{text}</text:p>"#));
    let mut drawing = Drawing::new()
        .common(r#"<style:style style:name="Quay" style:family="paragraph"><style:text-properties fo:font-size="14pt"/></style:style>"#)
        .page(&words("quay"));
    drawing.auto.push_str(&style("high"));
    let master = r#"style:name="Default" style:page-layout-name="PM1""#;
    let styles = drawing
        .styles_xml()
        .replace("</office:automatic-styles>", &format!("{}</office:automatic-styles>", style("low")))
        .replace(&format!("<style:master-page {master}/>"), &format!("<style:master-page {master}>{}</style:master-page>", words("wall")));
    let parts = [("content.xml", drawing.content_xml()), ("styles.xml", styles), ("meta.xml", drawing.meta_xml())];
    let source = package(DRAWING, parts.into_iter().map(|(name, text)| (name.to_owned(), text.into_bytes())).collect());
    assert_eq!(visit(&source).0, Vec::<String>::new());
}

/// Words typed in a shape take the place of its empty paragraphs, which are not looked for in the file: one with nothing in it, one that names a style, and two, which are a text of one line break.
#[test]
fn words_typed_in_a_shape_take_the_place_of_its_empty_paragraphs() {
    let empty = r#"<text:p text:style-name="P1"/>"#;
    for paragraphs in ["<text:p/>".to_owned(), empty.to_owned(), empty.repeat(2)] {
        let shape = rect("A", (2.0, 2.0, 4.0, 2.0), "").replace("<text:p/>", &paragraphs);
        let (found, dir) = visit(&Drawing::new().page(&shape).bytes());
        assert_eq!(found, Vec::<String>::new(), "the empty text comes back: {paragraphs}");
        let mut session = opened(&dir.path("b.diacraft"));
        let id = id_of(session.document().unwrap(), 0, "A");
        session.execute("shape.set_text", &json!({ "id": id, "text": "typed" })).unwrap();
        let said = session.execute("file.save_as", &json!({ "path": dir.path("e.odg") })).unwrap();
        let back = opened(&dir.path("e.odg"));
        let differs = check::explain(session.document().unwrap(), back.document().unwrap());
        assert_eq!(named(&said), Vec::<String>::new(), "{paragraphs}: {differs:?}");
    }
}

/// The shape whose markup named a style goes, and another shape has the style: a new file and the drawing's own hold it with that shape.
#[test]
fn a_style_is_not_missed_when_the_markup_that_named_it_goes_and_a_shape_has_it() {
    let note = r#"<ext:note draw:style-name="gr2"/></draw:custom-shape>"#;
    let beside = rect("B", (8.0, 2.0, 4.0, 2.0), "").replace("</draw:custom-shape>", note);
    let shapes = [rect_on("gr2", "A", (2.0, 2.0, 4.0, 2.0), ""), beside].concat();
    let (found, dir) = visit(&Drawing::new().page(&shapes).bytes());
    assert_eq!(found, Vec::<String>::new(), "a visit that keeps it");
    for (from, to) in [("b.diacraft", "e.odg"), ("a.odg", "f.odg")] {
        let mut session = opened(&dir.path(from));
        let id = id_of(session.document().unwrap(), 0, "B");
        session.execute("shape.delete", &json!({ "ids": [id] })).unwrap();
        let said = session.execute("file.save_as", &json!({ "path": dir.path(to) })).unwrap();
        assert_eq!(named(&said), Vec::<String>::new(), "{from}: {}", said["checked"]);
    }
}

/// The file's text of two paragraphs, of which one is left: the formatting of that one is asked for, and that of the other is not.
#[test]
fn a_text_with_fewer_paragraphs_than_its_file_had_is_asked_for_as_many_as_it_has() {
    let shape = rect("A", (2.0, 2.0, 4.0, 2.0), "").replace("<text:p/>", "<text:p>ebb</text:p><text:p>flood</text:p>");
    let (found, dir) = visit(&Drawing::new().page(&shape).bytes());
    assert_eq!(found, Vec::<String>::new(), "a visit that keeps it");
    let all = named_without(&dir, |text| text.ext.make_mut().odf.paragraphs.clear());
    assert_eq!(all, vec![Class::TextFormatting.id().to_owned()], "the file holds the formatting of neither paragraph");
    let mut session = opened(&dir.path("b.diacraft"));
    let id = id_of(session.document().unwrap(), 0, "A");
    session.execute("shape.set_text", &json!({ "id": id, "text": "ebb" })).unwrap();
    let said = session.execute("file.save_as", &json!({ "path": dir.path("e.odg") })).unwrap();
    assert_eq!(named(&said), Vec::<String>::new(), "{}", said["checked"]);
}

/// Takes the attribute `ext:owner` from the text box that the markup of a shape holds.
fn lose_the_owner(kept: &mut Kept) {
    for placed in kept.kept.nodes_mut() {
        if let RawNode::Element(el) = &mut placed.node
            && el.name.as_ref() == "draw:text-box"
        {
            el.attrs = RawAttrs::from_pairs(el.attrs.iter().filter(|(name, _)| *name != "ext:owner"));
        }
    }
}

fn lose_the_section(kept: &mut Kept) {
    kept.kept.nodes_mut().retain(|placed| !matches!(&placed.node, RawNode::Element(el) if el.name.as_ref() == "text:section"));
}

/// A custom shape has no text box: DiaCraft carries what the box held on the shape.
#[test]
fn what_a_flipped_text_box_holds_is_found_on_the_custom_shape_the_file_writes_it_as() {
    for axis in ["horizontal", "vertical"] {
        let (found, dir) = visit(&Drawing::new().page(BOXED).bytes());
        assert_eq!(found, Vec::<String>::new(), "a visit with no flip");
        let (said, session) = edited(&dir, "Notice", "shape.flip", |id| json!({ "ids": [id], "axis": axis }));
        let (found, differs) = differences(&dir, &said, &session);
        assert_eq!(found, Vec::<String>::new(), "{axis}: {differs:?}");
        let lost = named_without_on_the_shape(&dir, lose_the_owner);
        assert_eq!(lost, vec![Class::KeptData.id().to_owned()], "{axis}: one attribute of the box");
    }
}

#[test]
fn what_a_text_box_in_a_flipped_group_holds_is_found_in_the_file() {
    let group = format!(r#"<draw:g draw:name="Harbour">{BOXED}</draw:g>"#);
    let (_, dir) = visit(&Drawing::new().page(&group).bytes());
    let (said, session) = edited(&dir, "Harbour", "shape.flip", |id| json!({ "ids": [id], "axis": "horizontal" }));
    let (found, differs) = differences(&dir, &said, &session);
    assert!(!found.contains(&Class::KeptData.id().to_owned()), "{differs:?}");
}

/// The file flips the frame, and a flip in the session makes the writer give the box up for a custom shape.
#[test]
fn a_section_of_a_text_box_written_as_a_custom_shape_is_found_on_that_shape() {
    let frame = format!(
        r#"<draw:frame draw:name="Notice" svg:width="6cm" svg:height="4cm" draw:transform="scale (1 -1) translate (2cm 6cm)"><draw:text-box fo:min-height="3cm"><text:p>first</text:p>{SECTION}<text:p>second</text:p></draw:text-box></draw:frame>"#
    );
    let (_, dir) = visit(&Drawing::new().page(&frame).bytes());
    let (said, session) = edited(&dir, "Notice", "shape.flip", |id| json!({ "ids": [id], "axis": "horizontal" }));
    let (found, differs) = differences(&dir, &said, &session);
    assert!(!found.contains(&Class::KeptData.id().to_owned()), "{differs:?}");
    let lost = named_without_on_the_shape(&dir, lose_the_section);
    assert!(lost.contains(&Class::KeptData.id().to_owned()), "the section: {lost:?}");
}

/// The box of an empty text is kept whole on the shape; once words stand in it, what it held is on the box of the words.
#[test]
fn words_typed_in_an_empty_text_box_keep_what_the_box_held() {
    let empty = BOXED.replace("<text:p>first</text:p>", "<text:p/>");
    let (found, dir) = visit(&Drawing::new().page(&empty).bytes());
    assert_eq!(found, Vec::<String>::new(), "the empty box comes back");
    let (said, session) = edited(&dir, "Notice", "shape.set_text", |id| json!({ "id": id, "text": "typed" }));
    let (found, differs) = differences(&dir, &said, &session);
    assert_eq!(found, Vec::<String>::new(), "{differs:?}");
    let lost = named_tampered(&dir, "f.diacraft", |doc| first_text(doc).ext.make_mut().odf.kept.raw = RawAttrs::default());
    assert_eq!(lost, vec![Class::KeptData.id().to_owned()], "the attributes of the box");
}

/// What the file holds as a text box is looked for on its text alone: attributes moved from there to the shape are lost.
#[test]
fn what_a_text_box_lost_is_not_looked_for_on_the_shape_while_the_file_holds_a_text_box() {
    let (found, dir) = visit(&Drawing::new().page(BOXED).bytes());
    assert_eq!(found, Vec::<String>::new(), "a visit that keeps it");
    let moved = named_tampered(&dir, "b.diacraft", |doc| {
        let shape = first_shape(doc);
        let attrs = std::mem::take(&mut Arc::make_mut(shape.text.as_mut().unwrap()).ext.make_mut().odf.kept.raw);
        let text_box = RawElement { name: Arc::from("draw:text-box"), attrs, children: Vec::new() };
        shape.ext.make_mut().odf.kept.kept.push(0, RawNode::Element(text_box));
    });
    assert_eq!(moved, vec![Class::KeptData.id().to_owned()]);
}
