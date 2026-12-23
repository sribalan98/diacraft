//! The order: what is out of place, and the order the fixer gives.

use super::{breaks, keys, plan, section_keys};
use crate::layout::items::{Item, scan};

/// The name (or kind) of each item of `text` in the order the fixer gives.
fn planned(text: &str) -> Vec<String> {
    let found = scan(text).unwrap();
    plan(&found).unwrap().iter().map(|&i| label(&found.items[i])).collect()
}

fn label(item: &Item) -> String {
    if item.name.is_empty() { item.kind.word().to_owned() } else { item.name.clone() }
}

/// (the item out of place, the item before it that belongs after it) of each break of `text`.
fn out_of_place(text: &str) -> Vec<(String, String)> {
    let found = scan(text).unwrap();
    breaks(&keys(&found.items)).iter().map(|b| (label(&found.items[b.item]), label(&found.items[b.after]))).collect()
}

fn refusal(text: &str) -> String {
    plan(&scan(text).unwrap()).unwrap_err().to_string()
}

#[test]
fn an_item_before_one_of_an_earlier_section_is_out_of_place() {
    let text = "fn f() {}\nconst A: u8 = 1;\nstruct S;\nuse a::B;\nmod m;\n";
    assert_eq!(
        out_of_place(text),
        [("A".to_owned(), "f".to_owned()), ("S".to_owned(), "f".to_owned()), ("a::B".to_owned(), "f".to_owned()), ("m".to_owned(), "f".to_owned()),]
    );
    assert_eq!(planned(text), ["m", "a::B", "A", "S", "f"]);
}

#[test]
fn every_section_has_its_place_and_keeps_its_own_order() {
    let text = "\
#[cfg(test)]
mod tests;
fn f() {}
fn g() {}
impl S {}
type A = u8;
struct S;
struct T;
const Y: u8 = 1;
const X: u8 = 2;
mod z;
mod y;
macro_rules! m { () => {}; }
use b::B;
use a::A;
";
    assert_eq!(planned(text), ["z", "y", "b::B", "a::A", "m", "Y", "X", "S", "T", "A", "S", "f", "g", "tests"]);
}

#[test]
fn pub_comes_first_in_mod_and_use_and_inherent_impls_before_trait_ones_in_the_order_of_the_types() {
    let text = "\
mod a;
pub mod b;
use c::C;
pub use d::D;
struct S;
struct T;
impl Default for T {}
impl Default for S {}
impl T {}
impl Foreign {}
impl S {}
";
    assert_eq!(planned(text), ["b", "a", "d::D", "c::C", "S", "T", "S", "T", "Foreign", "S", "T"]);
}

#[test]
fn a_file_in_order_has_nothing_out_of_place() {
    let text = "//! D.\n\nmod a;\n\nuse b::B;\n\nconst C: u8 = 1;\n\nstruct S;\n\nimpl S {}\n\nfn f() {}\n";
    assert_eq!(out_of_place(text), []);
    let found = scan(text).unwrap();
    assert_eq!(plan(&found).unwrap(), (0..found.items.len()).collect::<Vec<_>>());
}

#[test]
fn a_use_of_a_macro_of_the_file_and_a_mod_after_one_stay_after_it() {
    let text = "\
fn f() {}
macro_rules! line {
    () => {};
}
pub(super) use line;
mod child;
use other::Thing;
";
    assert_eq!(planned(text), ["other::Thing", "line", "child", "line", "f"]);
}

#[test]
fn a_macro_called_before_its_definition_is_refused() {
    let text = "fn f() {\n    helper!();\n}\nmacro_rules! helper {\n    () => {};\n}\n";
    assert_eq!(refusal(text), "line 1: `helper!` is used before its `macro_rules!` at line 4");
    assert_eq!(
        planned("fn f() {\n    helper();\n}\nmacro_rules! helper {\n    () => {};\n}\n"),
        ["helper", "f"],
        "a fn named like the macro calls no macro"
    );
}

#[test]
fn two_macros_of_one_name_are_refused_unless_each_is_behind_a_cfg() {
    let text = "macro_rules! m {\n    () => {};\n}\nmacro_rules! m {\n    () => {};\n}\n";
    assert_eq!(refusal(text), "line 4: `macro_rules! m` is defined twice");
    let gated = "#[cfg(unix)]\nmacro_rules! m {\n    () => {};\n}\n#[cfg(windows)]\nmacro_rules! m {\n    () => {};\n}\n";
    assert!(plan(&scan(gated).unwrap()).is_ok());
}

#[test]
fn nothing_crosses_an_inline_module_or_an_extern_block() {
    let text = "fn f() {}\nstruct A;\n#[cfg(test)]\nmod tests {\n    fn t() {}\n}\nfn g() {}\nstruct B;\n";
    assert_eq!(planned(text), ["A", "f", "tests", "B", "g"]);
    let plain = "fn f() {}\nmod imp {}\nstruct B;\n";
    assert_eq!(planned(plain), ["f", "imp", "B"]);
}

#[test]
fn nothing_moves_above_a_macro_use_item_it_followed() {
    let text = "#[macro_use]\nmod macros;\npub mod b;\n";
    assert_eq!(planned(text), ["macros", "b"], "the pub mod would come first without the attribute");
}

#[test]
fn a_macro_call_keeps_its_place_after_the_item_before_it() {
    let text = "fn f() {}\nname_type!(A);\nstruct S;\nmake!(B);\n";
    assert_eq!(planned(text), ["S", "make", "f", "name_type"]);
    let first = "stencils!();\nfn f() {}\nstruct S;\n";
    assert_eq!(planned(first), ["stencils", "S", "f"], "a call at the head stays at the head");
}

#[test]
fn keys_by_section_alone_count_neither_groups_nor_aliases() {
    let text = "mod a;\npub mod b;\ntype A = u8;\nstruct S;\n";
    let found = scan(text).unwrap();
    assert_eq!(breaks(&keys(&found.items)).len(), 2);
    assert_eq!(breaks(&section_keys(&found.items)).len(), 0);
}
