use super::*;
use crate::Limits;
use crate::read::kept::keep::tests::*;

/// The caps summed over their items: the most faces, each of the least a declaration is, are a small part of the items a read has, so the faces' own cap and the read's cap are
/// two different things, and each is the one that binds where it should.
#[test]
fn the_most_faces_of_the_least_size_fit_the_items_of_a_read() {
    let least = FACE + 3 + 2 * 2 + 1;
    assert!(MAX_FACES * least < crate::limits::MAX_ITEMS / 10, "{} items for the most faces", MAX_FACES * least);
    // And the face past the cap is the one the cap refuses, whatever the items left.
    let limits = Limits::default();
    let mut r = Reader::new(&limits);
    r.faces.list.resize(MAX_FACES, FaceName { name_u: Arc::from(""), raw: RawAttrs::new(), ext: Default::default() });
    let names = Names::default();
    let tree = el(r#"<style:font-face xmlns:style="urn:x" style:name="one more"/>"#);
    match face(&mut r, &names, &tree, crate::read::styling::styles::File::Styles) {
        Err(OdgError::TooComplex { what: "font faces", max }) => assert_eq!(max, MAX_FACES as u64),
        other => panic!("{other:?}"),
    }
    assert_eq!(r.report.work.items, 0, "nothing was charged for the face that was refused");
}

/// A declaration's hash tells two declarations apart by any attribute, child, text or comment, and says the same for equal ones; the walk is counted.
#[test]
fn a_hash_tells_declarations_apart_by_anything_they_hold_and_counts_the_walk() {
    let base = r#"<a x="1"><b y="2">t</b><!--c--><?p d?></a>"#;
    let (hash, elements, attrs) = declaration_hash(&el(base));
    assert_eq!((elements, attrs), (2, 2), "an element and a child, and an attribute each");
    assert_eq!(declaration_hash(&el(base)).0, hash);
    // A text and a CDATA section are one kind of node.
    assert_eq!(declaration_hash(&el(r#"<a><b>t</b></a>"#)).0, declaration_hash(&el(r#"<a><b><![CDATA[t]]></b></a>"#)).0);
    for other in [
        r#"<a x="2"><b y="2">t</b><!--c--><?p d?></a>"#,
        r#"<a x="1"><b y="3">t</b><!--c--><?p d?></a>"#,
        r#"<a x="1"><b y="2">u</b><!--c--><?p d?></a>"#,
        r#"<a x="1"><b y="2">t</b><!--d--><?p d?></a>"#,
        r#"<a x="1"><b y="2">t</b><!--c--><?p e?></a>"#,
        r#"<a x="1"><c y="2">t</c><!--c--><?p d?></a>"#,
        r#"<a x="1"><b y="2">t</b><!--c--></a>"#,
        r#"<a x="1" z="0"><b y="2">t</b><!--c--><?p d?></a>"#,
        r#"<a x="1"><b y="2">t</b></a><!--c-->"#,
        r#"<a x="1"><b y="2"><i/>t</b><!--c--><?p d?></a>"#,
    ] {
        assert_ne!(declaration_hash(&el(other)).0, hash, "{other}");
    }
}

/// Nodes are the same only when every byte is, at every depth, and a different count is different; the walk is counted.
#[test]
fn nodes_are_the_same_only_when_every_byte_of_them_is() {
    let held = |text: &str| raw_element(&el(text));
    let same = |x: &str, y: &str| {
        let (tree, kept) = (el(x), held(y));
        let nodes: Vec<&RawNode> = kept.children.iter().collect();
        same_nodes(&tree.children, &nodes)
    };
    let base = r#"<a><b y="2"><c>t</c></b>u<!--k--></a>"#;
    assert_eq!(same(base, base), (true, 2, 1));
    for other in [
        r#"<a><b y="3"><c>t</c></b>u<!--k--></a>"#,
        r#"<a><b y="2"><c>x</c></b>u<!--k--></a>"#,
        r#"<a><b y="2"><d>t</d></b>u<!--k--></a>"#,
        r#"<a><b y="2"><c>t</c></b>v<!--k--></a>"#,
        r#"<a><b y="2"><c>t</c></b>u</a>"#,
        r#"<a><b y="2"><c>t</c></b>u<!--k--><e/></a>"#,
        r#"<a><b y="2" z="1"><c>t</c></b>u<!--k--></a>"#,
    ] {
        assert!(!same(base, other).0, "{other}");
    }
}
