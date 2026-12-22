use diacraft_opc::xml::Node;

use super::super::tree_bytes;
use super::*;

#[test]
fn the_largest_tree_is_noted_with_its_items_its_depth_and_its_longest_attribute_and_the_bytes_come_back() {
    let leaf = El { name: "b".into(), attrs: vec![("k".into(), "0123456789".into())], children: vec![] };
    let root = El { name: "a".into(), attrs: vec![("x".into(), "y".into())], children: vec![Node::El(leaf), Node::Text("t".into())] };
    let mut metrics = XmlMetrics::default();
    let bytes = metrics.note(&root);
    assert_eq!(bytes, tree_bytes(&root));
    // Elements `a` and `b`, their two attributes and the text: five items, two levels, a value of ten bytes.
    assert_eq!((metrics.items, metrics.depth, metrics.attr_bytes, metrics.tree_bytes), (5, 2, 10, bytes));
    // A smaller tree does not lower what the largest was.
    let small = El { name: "a".into(), attrs: vec![], children: vec![] };
    let smaller = metrics.note(&small);
    assert!(smaller < bytes);
    assert_eq!((metrics.items, metrics.depth, metrics.attr_bytes, metrics.tree_bytes), (5, 2, 10, bytes));
}

#[test]
fn a_very_deep_tree_is_walked_without_recursion() {
    let mut node = El { name: "z".into(), attrs: vec![], children: vec![] };
    for _ in 0..100_000 {
        node = El { name: "z".into(), attrs: vec![], children: vec![Node::El(node)] };
    }
    assert!(tree_bytes(&node) > 100_000 * std::mem::size_of::<El>() as u64);
    let mut metrics = XmlMetrics::default();
    metrics.note(&node);
    assert_eq!((metrics.items, metrics.depth), (100_001, 100_001));
    // Dropping the tree recurses once for each level, as the container's own parse depth cap (512) keeps from ever being a problem: leave it be.
    std::mem::forget(node);
}
