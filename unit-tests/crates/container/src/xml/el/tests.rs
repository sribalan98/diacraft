use super::*;

fn element(attrs: &[(&str, &str)], children: Vec<Node>) -> El {
    El { name: "a".to_owned(), attrs: attrs.iter().map(|(k, v)| ((*k).to_owned(), (*v).to_owned())).collect(), children }
}

#[test]
fn an_element_with_no_children_has_the_empty_text() {
    assert_eq!(element(&[], Vec::new()).plain_text(), Some(String::new()));
}

#[test]
fn text_and_cdata_are_joined() {
    let el = element(&[], vec![Node::Text("a".to_owned()), Node::CData("b".to_owned()), Node::Text("c".to_owned())]);
    assert_eq!(el.plain_text(), Some("abc".to_owned()));
}

#[test]
fn any_attribute_refuses_the_text_and_a_namespace_declaration_is_one() {
    let children = vec![Node::Text("a".to_owned())];
    assert_eq!(element(&[("id", "1")], children.clone()).plain_text(), None);
    assert_eq!(element(&[("xmlns", "urn:x")], children.clone()).plain_text(), None);
    assert_eq!(element(&[("xmlns:x", "urn:x")], children).plain_text(), None);
}

#[test]
fn a_child_element_comment_or_instruction_refuses_the_text() {
    let text = Node::Text("a".to_owned());
    for other in [Node::El(El::default()), Node::Comment("c".to_owned()), Node::Pi { target: "t".to_owned(), data: "d".to_owned() }] {
        assert_eq!(element(&[], vec![text.clone(), other.clone()]).plain_text(), None, "{other:?} after the text");
        assert_eq!(element(&[], vec![other.clone(), text.clone()]).plain_text(), None, "{other:?} before the text");
    }
}
