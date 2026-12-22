use std::sync::Arc;

use diacraft_doc::RawAttrs;

use super::*;

fn element(name: &str, attrs: &[(&str, &str)], children: Vec<RawNode>) -> RawElement {
    RawElement { name: Arc::from(name), attrs: RawAttrs::from_pairs(attrs.iter().copied()), children }
}

fn long_field(n: &str, b64: bool, text: &str) -> RawNode {
    let attrs: Vec<(&str, &str)> = if b64 { vec![("n", n), ("b64", "1")] } else { vec![("n", n)] };
    RawNode::Element(element("diacraft:s", &attrs, vec![RawNode::Text(Arc::from(text))]))
}

#[test]
fn an_attribute_names_a_blob_by_its_number_in_either_form_and_no_other_name_does() {
    assert_eq!(number_of_attr("blob", "12"), Some(12));
    assert_eq!(number_of_attr("blob-b64", "MTI="), Some(12), "the base64 of the digits");
    assert_eq!(number_of_attr("blob", "x"), None);
    assert_eq!(number_of_attr("blob", "4294967296"), None);
    assert_eq!(number_of_attr("blob-b64", "not base64!"), None);
    assert_eq!(number_of_attr("blob-b64", "eA=="), None, "the text is `x`");
    assert_eq!(number_of_attr("x:blob", "1"), None);
    assert_eq!(number_of_attr("thumb-blob", "1"), None);
}

#[test]
fn an_element_names_blobs_in_every_form_a_field_has_wherever_they_stand_in_it() {
    let deep = element("x:deep", &[("blob-b64", "NA==")], Vec::new());
    let root = element(
        "diacraft:future",
        &[("blob", "3"), ("blob", "3")],
        vec![
            RawNode::Element(element("x:inner", &[], vec![RawNode::Element(deep)])),
            long_field("blob", false, "5"),
            long_field("blob", true, "Ng=="),
            long_field("title", false, "7"),
            long_field("blob", false, "not a number"),
            RawNode::Text(Arc::from("blob=\"9\"")),
            RawNode::Element(element("x:s", &[("n", "blob")], Vec::new())),
        ],
    );
    assert_eq!(blobs_named_by(&root), [3, 4, 5, 6]);
    assert!(blobs_named_by(&element("diacraft:future", &[("size", "3")], Vec::new())).is_empty());
}
