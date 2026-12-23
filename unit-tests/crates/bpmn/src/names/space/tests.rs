use diacraft_container::xml::parse;

use super::*;
use crate::names::Names;

#[test]
fn a_prefix_stands_for_the_innermost_declaration_and_comes_back_after_it() {
    let root = parse(format!(r#"<a:x xmlns:a="{MODEL}"><a:y xmlns:a="{DIAGRAM}"/><z xmlns="{BOUNDS}"/></a:x>"#).as_bytes()).unwrap();
    let mut names = Names::default();
    names.enter(&root);
    assert_eq!(names.space(&root), Space::Model);
    let inner: Vec<_> = root.elements().collect();
    for (el, space) in inner.iter().zip([Space::Diagram, Space::Bounds]) {
        names.enter(el);
        assert_eq!(names.space(el), space);
        names.leave(el);
    }
    assert_eq!(names.binding("a"), Some(MODEL));
    assert_eq!(names.binding(""), None);
}
