use diacraft_container::xml::Node;

use super::*;
use crate::error::ErrorKind;

const LOOKS: &str = "http://www.yworks.com/xml/graphml";

/// An element of `declaring` elements that each declare a prefix, and after them `asking` ones that each have it in their name with nothing round them to bind it.
/// The prefix is too long for a scope to keep what it is bound to, so that each name is looked up.
fn crowd(declaring: usize, asking: usize) -> El {
    let prefix = "p".repeat(65);
    let declares = El { name: format!("{prefix}:a"), attrs: vec![(format!("xmlns:{prefix}"), LOOKS.to_owned())], children: Vec::new() };
    let asks = El { name: format!("{prefix}:b"), attrs: Vec::new(), children: Vec::new() };
    let children = std::iter::repeat_n(declares, declaring).chain(std::iter::repeat_n(asks, asking)).map(Node::El).collect();
    El { name: "data".to_owned(), attrs: Vec::new(), children }
}

/// Each of 8,100 names is looked for among 8,000 open elements, which is more than 64,000,000 steps.
#[test]
fn elements_held_open_beside_each_other_are_refused_past_the_steps_a_file_may_take() {
    let tree = crowd(8_000, 8_100);
    let root = At::root(&tree).unwrap();
    let error = root.children().collect::<Result<Vec<_>, _>>().err().unwrap();
    assert_eq!(error.kind, ErrorKind::TooLarge);
    assert_eq!(error.words, "the file holds more than 64000000 steps to find the namespace of each name");
}

/// The same elements, each let go before the next: the names that declare their prefix take a step each, and the others find no open element that declares it.
#[test]
fn elements_passed_one_by_one_take_steps_in_proportion_to_their_number() {
    let tree = crowd(8_000, 8_100);
    let root = At::root(&tree).unwrap();
    let looks = root.children().filter(|child| child.as_ref().unwrap().space == Space::Looks).count();
    assert_eq!((looks, root.steps()), (8_000, 8_000));
}

#[test]
fn the_looks_are_the_elements_of_the_looks_namespace_in_order() {
    let child = |name: &str| Node::El(El { name: name.to_owned(), attrs: Vec::new(), children: Vec::new() });
    let children = ["y:first", "other", "y:second", "z:first", "y:first"].map(child).into();
    let tree = El { name: "y:whole".to_owned(), attrs: vec![("xmlns:y".to_owned(), LOOKS.to_owned())], children };
    let root = At::root(&tree).unwrap();
    let names: Vec<&str> = root.looks().map(|look| look.unwrap().name()).collect();
    assert_eq!(names, ["first", "second", "first"]);
    let found = |name: &str| root.look(name).unwrap().map(|look| look.el);
    assert!(std::ptr::eq(found("first").unwrap(), root.looks().next().unwrap().unwrap().el));
    assert_eq!(found("second").map(El::local), Some("second"));
    assert!(found("other").is_none());
}
