use std::sync::Arc;

use diacraft_doc::{ForeignData, Media, RawElement, ShapeType, Text};

use super::*;

fn with_text(mut shape: Shape, parts: Vec<TextPart>) -> Shape {
    shape.text = Some(Arc::new(Text { parts, ..Text::default() }));
    shape
}

fn chars(text: &str) -> TextPart {
    TextPart::Chars(Arc::from(text))
}

/// A picture with no text.
fn picture() -> Shape {
    let media = Media { part: Arc::from("Pictures/p.png"), content_type: Arc::from("image/png"), bytes: Arc::from(&[1u8, 2, 3][..]) };
    let foreign = ForeignData { picture: Some(Arc::new(media)), ..ForeignData::default() };
    Shape { kind: ShapeType::Foreign, foreign: Some(Arc::new(foreign)), ..Shape::new(1) }
}

/// An element with a name and nothing in it.
fn element(name: &str) -> RawNode {
    RawNode::Element(RawElement { name: name.into(), attrs: diacraft_doc::RawAttrs::default(), children: Vec::new() })
}

/// The picture of a frame round the object `name`.
fn object(name: &str) -> Shape {
    let mut shape = picture();
    shape.ext.make_mut().odf.kept.kept.push(0, element(name));
    shape
}

#[test]
fn a_text_is_words_when_a_character_of_it_is_seen() {
    let field = |text: &str| TextPart::Fld { ix: 0, text: Arc::from(text) };
    for (parts, text, words) in [
        (Vec::new(), false, false),
        (vec![chars("Ab")], true, true),
        (vec![chars(" \n")], true, false),
        (vec![TextPart::Cp(0)], true, false),
        (vec![TextPart::Cp(0), field("7")], true, true),
        (vec![field("")], true, false),
    ] {
        let shape = with_text(picture(), parts);
        assert_eq!((holds_text(&shape), holds_words(&shape)), (text, words), "{:?}", shape.text);
    }
    assert!(!holds_text(&picture()) && !holds_words(&picture()));
}

#[test]
fn the_image_holds_the_text_of_a_picture_and_not_of_an_object() {
    assert!(in_image(&with_text(picture(), vec![chars("Ab")])));
    assert!(in_image(&with_text(picture(), vec![chars(" ")])), "a blank text is a text");
    assert!(!in_image(&picture()), "no text");
    assert!(!in_image(&with_text(Shape::new(1), vec![chars("Ab")])), "no picture");
    for name in ["draw:object", "draw:object-ole", "table:table", "draw:applet", "draw:plugin", "draw:floating-frame"] {
        assert!(is_object_frame(&object(name)), "{name}");
        assert!(!in_image(&with_text(object(name), vec![chars("Ab")])), "{name}");
    }
    assert!(!is_object_frame(&object("draw:image")), "another rendition of the picture");
}

#[test]
fn a_change_of_a_text_is_refused_where_the_file_has_no_place_for_it() {
    let words = |shape: Shape| with_text(shape, vec![chars("Ab")]);
    assert_eq!(refused(&picture(), &words(picture())), None);
    assert_eq!(refused(&words(picture()), &picture()), None);
    assert_eq!(refused(&object("draw:object"), &words(object("draw:object"))), Some(WORDS_OBJECT_FRAME));
    assert_eq!(refused(&picture(), &words(Shape::new(1))), Some(WORDS_OBJECT_FRAME), "a picture that is none any more");
    let mut theirs = picture();
    Arc::make_mut(theirs.foreign.as_mut().unwrap()).ext.make_mut().odf.kept.push(0, element("text:p"));
    assert_eq!(refused(&theirs, &words(theirs.clone())), Some(WORDS_TAKEN));
}

#[test]
fn the_paragraphs_of_the_image_a_frame_shows_are_its_words_and_those_of_the_other_renditions_are_not() {
    let child = |what: ChildKind| Kid::Child { what, open: (0, 1), lead: 0, close_start: 2, end: 3 };
    let para = || Kid::Para { open: (1, 2), empty: false, close_start: 2, end: 3, scope: 0, lead: 1, item: None, list: None };
    let alt = || Kid::Alt { desc: false, plain: true, lead: 4, end: 5, content: (4, 4) };
    let left = |mut kids: Vec<Kid>| {
        keep_shown_image(&mut kids);
        kids.len()
    };
    assert_eq!(left(vec![child(ChildKind::Image), para(), child(ChildKind::Image), para(), para()]), 2);
    assert_eq!(left(vec![child(ChildKind::Image), para(), para(), alt()]), 3);
    assert_eq!(left(vec![child(ChildKind::Image), para()]), 2);
    assert_eq!(
        left(vec![child(ChildKind::TextBox), para(), alt(), child(ChildKind::Image), para()]),
        3,
        "the words of a text frame are its text box's"
    );
    assert_eq!(left(vec![child(ChildKind::TextBox), para(), alt()]), 3, "a text frame with no image is left as it is");
    assert_eq!(left(Vec::new()), 0);
}
