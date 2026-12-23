use super::*;

pub(super) fn el(name: &str, attrs: &[(&str, &str)], children: Vec<RawElement>) -> RawElement {
    RawElement {
        name: Arc::from(name),
        attrs: RawAttrs::from_pairs(attrs.iter().copied()),
        children: children.into_iter().map(RawNode::Element).collect(),
    }
}

#[test]
fn a_kept_element_names_any_prefixed_id() {
    let e = el("x:A", &[("p:id", "1"), ("xmlns:p", "urn:x")], vec![el("B", &[("q:id", "2"), ("id", "3"), ("p:id", "1")], Vec::new())]);
    let got: Vec<String> = prefixed_ids(&e).iter().map(|v| v.to_string()).collect();
    assert_eq!(got, ["1", "2"]);
}
