use diacraft_container::xml::{El, parse};

use super::*;
use crate::read::error::ReadError;

pub(super) const TREE: &str = "<svg><g class=\"a b\" id=\"g\"><rect id=\"r\" class=\"c\" style=\"stroke: red\"/></g></svg>";

/// The path to the element with `id` in the tree, the root first.
fn path_to<'a>(el: &'a El, id: &str, path: &mut Vec<&'a El>) -> bool {
    path.push(el);
    if el.attr("id") == Some(id) || el.elements().any(|c| path_to(c, id, path)) {
        return true;
    }
    path.pop();
    false
}

pub(super) fn declared(css: &str, xml: &str, id: &str) -> Vec<(String, String)> {
    let root = parse(xml.as_bytes()).unwrap();
    let mut path = Vec::new();
    assert!(path_to(&root, id, &mut path), "no element {id}");
    let mut sheet = Sheet::default();
    sheet.add(css).unwrap();
    let inline = path.last().unwrap().attr("style").map(|s| declarations(s).unwrap()).unwrap_or_default();
    let mut found: Vec<(String, String)> =
        sheet.declared(&path, &inline, &mut Budget::new(1_000_000)).unwrap().into_iter().map(|(k, v)| (k.into(), v.into())).collect();
    found.sort();
    found
}

#[test]
fn a_rule_reaches_by_type_class_id_attribute_child_and_descendant() {
    let css = "rect{fill:#111} .c{fill:#222} g > rect{x:1} svg rect{y:2} g.a.b .c{z:3} #r{id:4} [class=\"c\"]{w:5} circle{fill:#999}";
    assert_eq!(
        declared(css, TREE, "r"),
        [("fill", "#222"), ("id", "4"), ("stroke", "red"), ("w", "5"), ("x", "1"), ("y", "2"), ("z", "3")].map(|(k, v)| (k.to_owned(), v.to_owned()))
    );
}

#[test]
fn the_cascade_is_importance_then_the_style_attribute_then_specificity_then_order() {
    let css = "#r{fill:#001} rect{fill:#002 !important} .c{stroke:blue} #r{opacity:0.1} rect{opacity:0.2} rect{opacity:0.3}";
    assert_eq!(declared(css, TREE, "r"), [("fill", "#002"), ("opacity", "0.1"), ("stroke", "red")].map(|(k, v)| (k.to_owned(), v.to_owned())));
}

#[test]
fn matching_is_charged_and_refused_past_its_budget() {
    let deep = format!("<svg>{}{}</svg>", "<g>".repeat(30), "</g>".repeat(30));
    let xml = deep.replacen("</g>", "<rect id=\"r\"/></g>", 1);
    let root = parse(xml.as_bytes()).unwrap();
    let mut path = Vec::new();
    assert!(path_to(&root, "r", &mut path));
    let mut sheet = Sheet::default();
    sheet.add("g g g g g g g g g g g g nothing rect{fill:red}").unwrap();
    let mut work = Budget::new(10);
    let refused = sheet.declared(&path, &[], &mut work);
    assert!(matches!(refused, Err(ReadError::TooLarge { what: "style rule tests", .. })));
    // A memo keeps a selector that never matches from trying every combination of ancestors.
    let mut work = Budget::new(1_000_000);
    assert!(sheet.declared(&path, &[], &mut work).unwrap().is_empty());
    assert!(work.used < 20_000, "{} tests", work.used);
}

#[test]
fn a_brace_in_a_quoted_value_does_not_end_the_rule() {
    assert_eq!(
        declared(".unused{font-family:'}'} rect{fill:red}", TREE, "r"),
        [("fill", "red"), ("stroke", "red")].map(|(k, v)| (k.to_owned(), v.to_owned()))
    );
}

#[test]
fn a_comment_in_a_style_attribute_is_removed() {
    let xml = "<svg><rect id=\"r\" style=\"/* note */fill:red\"/></svg>";
    assert_eq!(declared("", xml, "r"), [("fill", "red")].map(|(k, v)| (k.to_owned(), v.to_owned())));
}

#[test]
fn a_compound_with_two_different_ids_matches_nothing() {
    for id in ["a", "r"] {
        let xml = format!("<svg><rect id=\"{id}\"/></svg>");
        assert!(declared("#a#r{fill:red}", &xml, id).is_empty(), "id {id}");
    }
    assert_eq!(declared("#r#r{fill:red}", "<svg><rect id=\"r\"/></svg>", "r"), [("fill", "red")].map(|(k, v)| (k.to_owned(), v.to_owned())));
}
