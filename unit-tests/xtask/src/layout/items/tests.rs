//! The scan: what each item is, what it holds, and what it refuses.

use super::{Item, Scan, scan};

pub(super) fn items(text: &str) -> Vec<Item> {
    scan(text).unwrap().items
}

/// `kind name` of each item.
pub(super) fn shape(text: &str) -> Vec<String> {
    items(text).iter().map(|i| format!("{} {}", i.kind.word(), i.name).trim_end().to_owned()).collect()
}

/// The text of the item called `name`, with its comments and attributes.
fn chunk<'a>(text: &'a str, name: &str) -> &'a str {
    let scan: Scan = scan(text).unwrap();
    let item = scan.items.into_iter().find(|i| i.name == name).unwrap();
    text.get(item.span).unwrap()
}

fn refusal(text: &str) -> String {
    scan(text).unwrap_err().to_string()
}

#[test]
fn an_impl_is_for_the_last_name_of_its_type() {
    let text = "\
impl<'a> From<&'a str> for Foo<'a> {}
impl fmt::Display for crate::a::Bar {}
impl<T> Trait for &mut dyn Baz<T> {}
impl<F: for<'x> Fn(&'x u8)> Holder<F> {}
impl From<[u8; 2]> for [u16; 2] {}
impl<T> Marker for (T, T) {}
";
    let found: Vec<(Option<String>, bool)> = items(text).iter().map(|i| (i.self_type.clone(), i.trait_impl)).collect();
    let names: Vec<(Option<&str>, bool)> = found.iter().map(|(n, t)| (n.as_deref(), *t)).collect();
    assert_eq!(names, [(Some("Foo"), true), (Some("Bar"), true), (Some("Baz"), true), (Some("Holder"), false), (None, true), (None, true)]);
}

#[test]
fn braces_and_semicolons_in_literals_and_comments_end_nothing() {
    let text = "\
const A: &str = \"};{\";
const B: char = '{';
const C: char = '\\'';
const D: &str = r#\"} \"; {\"#;
const E: &[u8] = b\"(\";

/* } ; { */
fn f() {
    let _ = ['\"', '}'];
}
struct S<const N: usize = { 1 + 1 }>;
";
    assert_eq!(shape(text), ["const A", "const B", "const C", "const D", "const E", "fn f", "type S"]);
}

#[test]
fn an_item_holds_its_docs_its_comments_and_its_attributes() {
    let text = "\
use a::B;

// Why the next one is here.
/// What it is.
#[derive(Debug)]
// Between the attributes.
#[must_use]
struct S; // trailing

/* block */
fn f() {}
";
    assert_eq!(
        chunk(text, "S"),
        "// Why the next one is here.\n/// What it is.\n#[derive(Debug)]\n// Between the attributes.\n#[must_use]\nstruct S; // trailing"
    );
    assert_eq!(chunk(text, "f"), "/* block */\nfn f() {}");
}

#[test]
fn a_file_header_stays_with_the_preamble_and_a_comment_on_the_first_item_does_not() {
    let header = "// Copyright.\n\n//! Docs.\n// A note.\n\nuse a::B;\n";
    assert_eq!(chunk(header, ""), "// Copyright.\n\n//! Docs.\n// A note.");
    let lead = "//! Docs.\n\n// About the import.\nuse a::B;\n";
    assert_eq!(chunk(lead, "a::B"), "// About the import.\nuse a::B;");
}

#[test]
fn a_comment_touching_the_items_before_and_after_it_is_refused() {
    let text = "const A: u8 = 1;\n// whose is this\nconst B: u8 = 2;\n";
    assert_eq!(refusal(text), "line 2: a comment touches the items before and after it: a blank line must say which it belongs to");
    let attribute = "fn a() {}\n// whose\n#[test]\nfn b() {}\n";
    assert!(refusal(attribute).contains("touches the items"), "{}", refusal(attribute));
}

#[test]
fn a_blank_line_says_whose_a_comment_is() {
    let above = "const A: u8 = 1;\n// more about A\n\nconst B: u8 = 2;\n";
    assert_eq!(chunk(above, "A"), "const A: u8 = 1;\n// more about A");
    let below = "const A: u8 = 1;\n\n// about B\nconst B: u8 = 2;\n";
    assert_eq!(chunk(below, "B"), "// about B\nconst B: u8 = 2;");
    let doc = "const A: u8 = 1;\n/// about B\nconst B: u8 = 2;\n";
    assert_eq!(chunk(doc, "B"), "/// about B\nconst B: u8 = 2;");
    let separated = "const A: u8 = 1;\n\n/// about B\n\nconst B: u8 = 2;\n";
    assert_eq!(chunk(separated, "B"), "/// about B\n\nconst B: u8 = 2;");
}

#[test]
fn a_cfg_is_test_code_only_when_no_shipped_build_meets_it() {
    let text = "\
#[cfg(any(windows, test))]
fn a() {}
#[cfg(any(test, feature = \"test-support\"))]
fn b() {}
";
    let found = items(text);
    let test_of = |name: &str| found.iter().find(|i| i.name == name).unwrap().test;
    assert!(!test_of("a"));
    assert!(test_of("b"));
}

#[test]
fn the_comments_after_the_last_item_are_the_footer_or_trail_it() {
    let footer = "fn a() {}\n\n// end\n";
    let found = scan(footer).unwrap();
    assert_eq!(footer.get(found.footer..), Some("// end\n"));
    let trailing = "fn a() {}\n// about a\n";
    assert_eq!(chunk(trailing, "a"), "fn a() {}\n// about a");
    assert_eq!(scan(trailing).unwrap().footer, trailing.len());
}

#[test]
fn a_file_that_does_not_split_surely_is_refused_with_its_line() {
    assert_eq!(refusal("fn a() {\n"), "line 1: the delimiters do not balance");
    assert_eq!(refusal("fn a() {}\n}\n"), "line 2: an item this scan does not know");
    assert_eq!(refusal("fn a() { ( } )\n"), "line 1: the delimiters do not balance");
    assert_eq!(refusal("const A: u8 = 1\n"), "line 1: an item does not end");
    assert_eq!(refusal("const A: &str = \"open;\n"), "line 1: a string is not closed");
    assert_eq!(refusal("/* open\nfn a() {}\n"), "line 1: a block comment is not closed");
    assert_eq!(refusal("fn a() {}\r\n"), "line 1: has a carriage return");
    assert_eq!(refusal("fn a() {}\nmacro!(x)\n"), "line 2: a macro call without its semicolon");
    assert_eq!(refusal("fn a() {}\n#![allow(dead_code)]\n"), "line 2: an inner attribute after an item");
    assert_eq!(refusal("banana;\n"), "line 1: an item this scan does not know");
}

#[test]
fn an_empty_file_or_one_of_comments_has_no_item() {
    assert!(items("").is_empty());
    assert_eq!(items("//! Only docs.\n").len(), 1);
    assert_eq!(items("// only a note\n").len(), 1);
}
