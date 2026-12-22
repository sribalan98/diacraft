use super::*;
use crate::read::css::tests::{TREE, declared};

#[test]
fn comments_and_at_rules_are_passed_over_and_the_media_and_import_ones_noted() {
    let mut sheet = Sheet::default();
    sheet.add("/* {fill:red} */ @import url(x.css); @media print { rect { fill: red } } @font-face { x: y } rect { fill: blue }").unwrap();
    assert!(sheet.imports && sheet.conditional);
    assert!(!sheet.unsupported_selector);
    assert_eq!(
        declared("@media print { rect { fill: red } } rect { fill: blue }", TREE, "r"),
        [("fill", "blue"), ("stroke", "red")].map(|(k, v)| (k.to_owned(), v.to_owned()))
    );
}

#[test]
fn a_state_selects_nothing_and_an_unsupported_selector_is_reported_only_when_it_says_how_things_look() {
    let mut sheet = Sheet::default();
    sheet.add("rect:hover{fill:red} a ~ b { cursor: pointer }").unwrap();
    assert!(!sheet.unsupported_selector);
    sheet.add("g + rect { fill: red }").unwrap();
    assert!(sheet.unsupported_selector);
    for selector in ["rect:nth-child(2)", "a::before", "g ~ rect", "rect:not(.c)"] {
        let mut sheet = Sheet::default();
        sheet.add(&format!("{selector}{{fill:red}}")).unwrap();
        assert!(sheet.unsupported_selector, "{selector}");
    }
}

#[test]
fn rules_and_declarations_are_capped() {
    let mut sheet = Sheet::default();
    let many = "a,".repeat(MAX_RULES + 1);
    assert!(matches!(sheet.add(&format!("{many}b{{fill:red}}")), Err(ReadError::TooLarge { what: "style rules", .. })));
    assert!(matches!(declarations(&"x:1;".repeat(MAX_DECLARATIONS + 1)), Err(ReadError::TooLarge { .. })));
    assert_eq!(declarations("fill:url('a;b') !IMPORTANT; stroke : red").unwrap().len(), 2);
}
