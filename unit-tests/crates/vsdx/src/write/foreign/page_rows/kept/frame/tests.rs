use std::collections::HashMap;

use diacraft_doc::{Passthrough, Placed, RawElement, RawNode};

use super::super::tests::el;
use super::super::{MAX_IDS_PER_NODE, NS_REL, Renames, ids_of, is_rel_id, prefixed_ids, renamed};
use super::*;

fn kept(nodes: Vec<RawElement>) -> Passthrough {
    Passthrough::from_nodes(nodes.into_iter().map(|e| Placed { after: 0, node: RawNode::Element(e) }).collect())
}

fn foreign(rel: &[(&str, &str)]) -> RawElement {
    el("ForeignData", &[("ForeignType", "Bitmap")], vec![el("Rel", rel, Vec::new())])
}

fn root_with(attrs: &[(&str, &str)]) -> Rc<Frame> {
    Frame::enter(&Rc::new(Frame::default()), &RawAttrs::from_pairs(attrs.iter().copied()))
}

fn ids(k: &Passthrough, outer: &Rc<Frame>) -> Vec<(usize, String)> {
    ids_of(k, outer).into_iter().map(|k| (k.at, k.id.to_string())).collect()
}

#[test]
fn an_id_is_a_relationship_id_by_the_binding_of_its_prefix_and_r_is_bound_by_the_root() {
    let none = Rc::new(Frame::default());
    // `r` with no declaration is the root's.
    assert_eq!(ids(&kept(vec![foreign(&[("r:id", "rId1")])]), &none), [(0, "rId1".to_owned())]);
    // Another prefix bound on the element, or around it, names one too; `r` bound elsewhere does not.
    let own = foreign(&[("rel:id", "rId2"), ("xmlns:rel", NS_REL)]);
    assert_eq!(ids(&kept(vec![own]), &none), [(0, "rId2".to_owned())]);
    let outer = root_with(&[("xmlns:rel", NS_REL), ("xmlns:r", "urn:other")]);
    assert_eq!(ids(&kept(vec![foreign(&[("rel:id", "rId3")])]), &outer), [(0, "rId3".to_owned())]);
    assert!(ids(&kept(vec![foreign(&[("r:id", "rId4")])]), &outer).is_empty(), "r is bound elsewhere around the shape");
    // The nearest declaration wins: an element that binds `r` again inside markup that bound it elsewhere.
    let inside = el("x:Wrap", &[("xmlns:r", "urn:other")], vec![el("Rel", &[("xmlns:r", NS_REL), ("r:id", "rId5")], Vec::new())]);
    assert_eq!(ids(&kept(vec![inside]), &none), [(0, "rId5".to_owned())]);
    // Not ids: an attribute with no prefix, a declaration, another local name.
    let plain = el("ForeignData", &[("id", "a"), ("xmlns:id", NS_REL), ("r:ids", "b")], Vec::new());
    assert!(ids(&kept(vec![plain]), &none).is_empty());
}

#[test]
fn each_node_names_an_id_once_in_the_order_of_the_nodes_and_deep_ones_are_found() {
    let deep = (0..40).fold(el("Rel", &[("r:id", "rId9")], Vec::new()), |inner, _| el("x:In", &[], vec![inner]));
    let k = kept(vec![foreign(&[("r:id", "rId1")]), el("Two", &[("r:id", "rId1")], vec![el("Rel", &[("r:id", "rId1")], Vec::new())]), deep]);
    assert_eq!(ids(&k, &Rc::new(Frame::default())), [(0, "rId1".to_owned()), (1, "rId1".to_owned()), (2, "rId9".to_owned())]);
}

#[test]
fn a_rename_changes_the_relationship_ids_of_one_node_and_nothing_else() {
    let k = kept(vec![
        el("ForeignData", &[("Note", "rId1")], vec![el("Rel", &[("r:id", "rId1")], Vec::new()), el("Rel", &[("r:id", "rId2")], Vec::new())]),
        foreign(&[("r:id", "rId1")]),
    ]);
    let renames: Renames = HashMap::from([(0, HashMap::from([(Arc::from("rId1"), Arc::from("rId7"))]))]);
    let out = renamed(&k, &renames, &Rc::new(Frame::default()));
    let first = match &out.iter().next().unwrap().node {
        RawNode::Element(e) => e.clone(),
        _ => panic!("an element"),
    };
    assert_eq!(first.attrs.get("Note"), Some("rId1"), "an attribute that is no relationship id keeps its text");
    let rels: Vec<Option<&str>> = first
        .children
        .iter()
        .map(|c| match c {
            RawNode::Element(e) => e.attrs.get("r:id"),
            _ => None,
        })
        .collect();
    assert_eq!(rels, [Some("rId7"), Some("rId2")]);
    assert_eq!(out.iter().nth(1), k.iter().nth(1), "the other node is as it was");
    assert_eq!(ids_of(&out, &Rc::new(Frame::default())).len(), 3);
}

#[test]
fn a_prefix_is_looked_up_in_the_innermost_declarations_and_a_node_is_looked_at_to_its_caps() {
    // 100 prefixes bound to the namespace, on two frames: the 64 innermost are looked up, and a prefix declared farther out is no relationships prefix.
    let decls: Vec<(String, String)> = (0..100).map(|n| (format!("xmlns:p{n}"), NS_REL.to_owned())).collect();
    let outer = root_with(&decls.iter().take(50).map(|(a, b)| (a.as_str(), b.as_str())).collect::<Vec<_>>());
    let frame = Frame::enter(&outer, &RawAttrs::from_pairs(decls.iter().skip(50).map(|(a, b)| (a.as_str(), b.as_str()))));
    assert!(is_rel_id(&frame, "p99:id") && is_rel_id(&frame, "p36:id"), "within the 64 innermost");
    assert!(!is_rel_id(&frame, "p35:id") && !is_rel_id(&frame, "p0:id"), "past them, a prefix is read as one that is not declared");
    assert!(is_rel_id(&frame, "r:id"), "r is declared nowhere, and the root binds it");
    let far = Frame::enter(&root_with(&[("xmlns:r", "urn:other")]), &RawAttrs::from_pairs(decls.iter().map(|(a, b)| (a.as_str(), b.as_str()))));
    assert!(is_rel_id(&far, "r:id"), "a binding of r past the 64 innermost is not looked at");
    // A node with 40 ids gets rows for 16, and one with 100 attributes that may be ids and are not is looked at for 64.
    let attrs: Vec<(String, String)> = (0..40).map(|n| (format!("r{n}:id"), format!("rId{n}"))).collect();
    let mut with_decls = attrs.clone();
    with_decls.extend((0..40).map(|n| (format!("xmlns:r{n}"), NS_REL.to_owned())));
    let wide = RawElement {
        name: Arc::from("x:Wide"),
        attrs: RawAttrs::from_pairs(with_decls.iter().map(|(a, b)| (a.as_str(), b.as_str()))),
        children: Vec::new(),
    };
    assert_eq!(ids_of(&kept(vec![wide.clone()]), &Rc::new(Frame::default())).len(), MAX_IDS_PER_NODE);
    assert_eq!(prefixed_ids(&wide).len(), MAX_IDS_PER_NODE);
    let not_ids: Vec<(String, String)> = (0..100).map(|n| (format!("q{n}:id"), format!("v{n}"))).collect();
    let tail = el("Rel", &[("r:id", "rId1")], Vec::new());
    let busy = RawElement {
        name: Arc::from("x:Busy"),
        attrs: RawAttrs::from_pairs(not_ids.iter().map(|(a, b)| (a.as_str(), b.as_str()))),
        children: vec![RawNode::Element(tail)],
    };
    assert!(ids_of(&kept(vec![busy]), &Rc::new(Frame::default())).is_empty(), "the node's walk ends after 64 attributes that are not ids");
}
