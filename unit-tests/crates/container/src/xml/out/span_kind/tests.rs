use super::*;
use crate::xml::El;

#[test]
fn an_element_is_an_element_span() {
    assert_eq!(SpanKind::from(&Node::El(El::default())), SpanKind::Element);
}

#[test]
fn text_is_a_text_span() {
    assert_eq!(SpanKind::from(&Node::Text("a".to_owned())), SpanKind::Text);
}

#[test]
fn cdata_is_a_cdata_span() {
    assert_eq!(SpanKind::from(&Node::CData("a".to_owned())), SpanKind::CData);
}

#[test]
fn a_comment_is_a_comment_span() {
    assert_eq!(SpanKind::from(&Node::Comment("a".to_owned())), SpanKind::Comment);
}

#[test]
fn a_processing_instruction_is_a_pi_span() {
    assert_eq!(SpanKind::from(&Node::Pi { target: "t".to_owned(), data: "d".to_owned() }), SpanKind::Pi);
}
