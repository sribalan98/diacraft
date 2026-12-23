//! The part a shape's relationship ids belong to (`docs/diacraft-format.md` 3.7): how a page part says it, which names are read, and what a drawing that says none is.

use std::sync::Arc;

use diacraft_container::Limits;
use diacraft_doc::{Document, ForeignData, Kept, Media, Page, REL_SOURCE, RawAttrs, Shape, ShapeType};
use diacraft_sheetxml::model::{Budget, content_stamp};

use crate::model::model_util::{Packed, pack, round_trip, unpack};

const PART: &str = "/pages/page2.xml";

const WORD: &str = r#" rel-source="/pages/page2.xml""#;

/// A page with no part that holds a box and an embedded object, whose ids belong to `part`.
fn drawing(part: Option<&str>) -> Document {
    let picture = Media { part: Arc::from("/media/image1.png"), content_type: Arc::from("image/png"), bytes: Arc::from(&b"picture"[..]) };
    let object = ForeignData {
        attrs: RawAttrs::from_pairs([("ForeignType", "Object")]),
        rel_id: Some(Arc::from("rId1")),
        picture: Some(Arc::new(picture)),
        ..ForeignData::default()
    };
    let mut shape = Shape { kind: ShapeType::Foreign, foreign: Some(Arc::new(object)), ..Shape::new(2) };
    shape.set_rel_source(part);
    let mut page = Page::new(1, "Copy");
    page.push_shape(Arc::new(Shape::new(1)));
    page.push_shape(Arc::new(shape));
    let mut doc = Document::new_blank();
    doc.pages = std::iter::once(Arc::new(page)).collect();
    doc
}

fn page_text(packed: &Packed) -> String {
    String::from_utf8(packed.pages[0].clone()).unwrap()
}

/// The drawing of `packed` with the text `from` of its page, which stands there once, put as `to`.
fn with_page(packed: Packed, from: &str, to: &str) -> Packed {
    let text = page_text(&packed);
    assert_eq!(text.matches(from).count(), 1, "{from}: {text}");
    Packed { pages: vec![text.replace(from, to).into_bytes()], ..packed }
}

fn object_of(doc: &Document) -> Shape {
    let page = doc.pages.iter().next().unwrap();
    Shape::clone(page.shapes.iter().find(|s| s.id == 2).unwrap())
}

#[test]
fn the_part_is_one_attribute_of_the_shape_and_comes_back() {
    let doc = drawing(Some(PART));
    let text = page_text(&pack(&doc));
    assert_eq!(text.matches(WORD).count(), 1, "{text}");
    assert!(
        !text.contains(REL_SOURCE) && !text.contains("<diacraft:vsdx") && !text.contains("<diacraft:ext"),
        "nothing else is written for it: {text}"
    );
    let back = round_trip(&doc);
    assert_eq!(object_of(&back).rel_source(), Some(PART));
    assert_eq!(back, doc);
}

#[test]
fn a_shape_that_names_no_part_is_written_with_nothing_of_it() {
    let text = page_text(&pack(&drawing(None)));
    assert_eq!(text, page_text(&pack(&drawing(Some(PART)))).replace(WORD, ""));
    assert!(!text.contains("rel-source"), "{text}");
}

#[test]
fn the_part_stands_beside_the_other_things_a_shape_keeps_for_vsdx() {
    let mut doc = drawing(Some(PART));
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    let mut shape = object_of(&drawing(Some(PART)));
    let kept = Kept { raw: RawAttrs::from_pairs([("Kept", "1")]), ..Kept::default() };
    shape.ext.make_mut().vsdx.0.insert(0, (Arc::from("Element"), kept.clone()));
    page.shapes.set(1, Arc::new(shape)).unwrap();
    let back = object_of(&round_trip(&doc));
    assert_eq!(back.rel_source(), Some(PART));
    assert_eq!(back.ext.get().unwrap().vsdx.0.iter().find(|(key, _)| &**key == "Element").map(|(_, held)| held), Some(&kept));
}

#[test]
fn a_name_that_no_part_can_have_is_read_as_none_and_the_shape_keeps_its_picture() {
    let plain = drawing(None);
    let long = format!("/{}", "a".repeat(1024));
    let longer = format!("/{}", "a".repeat(100_000));
    for bad in ["", "/", "pages/page2.xml", "/pages/", "/pages//page2.xml", "/pages/..", "\\pages", "/a&#9;b", &long, &longer] {
        let packed = with_page(pack(&drawing(Some(PART))), WORD, &format!(r#" rel-source="{bad}""#));
        let (back, notes) = unpack(&packed).unwrap();
        assert!(notes.is_empty(), "{notes:?}");
        assert_eq!(object_of(&back).rel_source(), None);
        assert_eq!(back, plain, "the drawing is the one that names none, its picture there");
    }
}

#[test]
fn the_part_is_read_in_each_form_a_text_attribute_has() {
    let shape_end = "</diacraft:shape>";
    let forms = [(r#" rel-source-b64="L3BhZ2VzL3BhZ2UyLnhtbA==""#, ""), ("", r#"<diacraft:s n="rel-source">/pages/page2.xml</diacraft:s>"#)];
    for (attribute, child) in forms {
        let packed = with_page(pack(&drawing(Some(PART))), WORD, attribute);
        let text = page_text(&packed);
        let at = text.rfind(shape_end).unwrap();
        let text = format!("{}{child}{}", &text[..at], &text[at..]);
        let (back, _) = unpack(&Packed { pages: vec![text.into_bytes()], ..packed }).unwrap();
        assert_eq!(object_of(&back).rel_source(), Some(PART), "{attribute}{child}");
    }
}

#[test]
fn what_a_file_keeps_under_the_models_own_key_names_no_part() {
    let rest = format!(
        r##"<diacraft:ext><diacraft:vsdx><diacraft:rest key="{REL_SOURCE}"><diacraft:attr name="part" value="{PART}"/></diacraft:rest></diacraft:vsdx></diacraft:ext></diacraft:shape>"##
    );
    let packed = pack(&drawing(None));
    let text = page_text(&packed);
    let at = text.rfind("</diacraft:shape>").unwrap();
    let text = format!("{}{rest}{}", &text[..at], &text[at + "</diacraft:shape>".len()..]);
    let (back, _) = unpack(&Packed { pages: vec![text.into_bytes()], ..packed }).unwrap();
    assert_eq!(object_of(&back).rel_source(), None);
    assert!(object_of(&back).ext.get().is_none_or(|slot| slot.vsdx.0.is_empty()));
}

#[test]
fn a_drawing_that_names_no_part_keeps_its_content_stamp_and_one_that_does_has_another() {
    let stamp = |doc: &Document| content_stamp(doc, &mut Budget::for_open(&Limits::default())).unwrap().text();
    let mut taken_off = drawing(Some(PART));
    let mut shape = object_of(&taken_off);
    shape.set_rel_source(None);
    Arc::make_mut(taken_off.pages.get_mut(0).unwrap()).shapes.set(1, Arc::new(shape)).unwrap();
    assert_eq!(stamp(&taken_off), stamp(&drawing(None)));
    assert_ne!(stamp(&drawing(Some(PART))), stamp(&drawing(None)));
    assert_ne!(stamp(&drawing(Some(PART))), stamp(&drawing(Some("/pages/page3.xml"))));
}
