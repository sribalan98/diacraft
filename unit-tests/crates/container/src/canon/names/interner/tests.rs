use super::super::tests::{RULE, RULES, doc};
use super::super::{resolve_within, scan, weight};
use super::*;
use crate::work::Work;
use crate::xml::{El, Node};

/// The `s:autos` of a document.
fn find(root: &El) -> &El {
    root.children
        .iter()
        .find_map(|node| match node {
            Node::El(el) if el.name == "s:autos" => Some(el),
            _ => None,
        })
        .unwrap()
}

#[test]
fn past_the_budget_every_name_is_read_as_written_whichever_document_is_first() {
    let (small, big) = (doc(&["x"], "1"), doc(&["x", "y", "z", "w"], &"1".repeat(100)));
    let mut work = Work::default();
    let (w_small, w_big) = (weight(find(&small)).0, weight(find(&big)).0);
    assert!(w_small < w_big);
    // A budget the larger container passes: every name is read as written, in both orders; one it does not: the names are read.
    for budget in [w_small, w_big - 1] {
        assert!(resolve_within(&RULES, &small, &big, &mut work, budget).unwrap().is_none(), "{budget}");
        assert!(resolve_within(&RULES, &big, &small, &mut work, budget).unwrap().is_none(), "{budget}, the other way");
    }
    assert!(resolve_within(&RULES, &small, &big, &mut work, w_big).unwrap().is_some());
    assert!(resolve_within(&RULES, &big, &small, &mut work, w_big).unwrap().is_some());
    // What the weight bounds is what is held.
    let mut interner = Interner::new(u64::MAX / 8);
    let _ = scan(&RULES, &RULE, &big, &mut interner, 0, &mut Work::default()).unwrap();
    assert!(interner.held < w_big, "{} held, {w_big} weighed", interner.held);
}

#[test]
fn the_same_content_under_any_number_of_names_is_held_once() {
    let held = |names: &[&str]| {
        let mut interner = Interner::new(u64::MAX / 8);
        let _ = scan(&RULES, &RULE, &doc(names, &"1".repeat(100)), &mut interner, 0, &mut Work::default()).unwrap();
        interner.held
    };
    assert_eq!(held(&["x"]), held(&["x", "y", "z"]), "three of one content are held as one");
    assert!(held(&["x"]) > 0);
}
