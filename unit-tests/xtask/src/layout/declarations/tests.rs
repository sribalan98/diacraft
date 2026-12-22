//! The declaration lines: the mirror path, the last place and the names a source file may declare.

use super::check;
use crate::test_support::Tree;

const TESTS: &str = "#[cfg(test)]\n#[path = \"../../../unit-tests/crates/a/src/draw/tests.rs\"]\nmod tests;\n";
const PROOFS: &str = "#[cfg(kani)]\n#[path = \"../../../kani-tests/crates/a/src/draw/kani_k1.rs\"]\nmod kani_k1;\n";

/// What the check says of `crates/a/src/draw.rs` with the text `draw`, with its mirror files and `more` there.
fn says(name: &str, draw: &str, more: &[(&str, &str)]) -> String {
    let mut files = vec![
        ("crates/a/src/lib.rs", "mod draw;\n"),
        ("crates/a/src/draw.rs", draw),
        ("unit-tests/crates/a/src/draw/tests.rs", ""),
        ("kani-tests/crates/a/src/draw/kani_k1.rs", ""),
    ];
    files.extend_from_slice(more);
    let found = check(&Tree::new(name, &files).repo());
    found.iter().map(|f| format!("{}: {}", f.path, f.what)).collect::<Vec<_>>().join("\n")
}

#[test]
fn declarations_at_the_mirror_path_as_the_last_lines_pass() {
    assert_eq!(says("good", &format!("fn f() {{}}\n\n{TESTS}\n{PROOFS}"), &[]), "");
}

#[test]
fn a_declaration_with_another_path_names_the_one_it_must_use() {
    let wrong = "#[cfg(test)]\n#[path = \"../../unit-tests/crates/a/src/draw/tests.rs\"]\nmod tests;\n";
    let said = says("path", wrong, &[]);
    assert!(said.contains("`mod tests;` must be declared with `#[path = \"../../../unit-tests/crates/a/src/draw/tests.rs\"]`"), "{said}");
    let sibling = says("sibling", "#[cfg(test)]\nmod tests;\n", &[("crates/a/src/draw/tests.rs", "")]);
    assert!(sibling.contains("must be declared with `#[path ="), "{sibling}");
}

#[test]
fn a_kani_module_of_any_name_mirrors_to_a_file_of_that_name() {
    let other = "#[cfg(kani)]\n#[path = \"../../../kani-tests/crates/a/src/draw/kani_k1.rs\"]\nmod kani_k2;\n";
    let said = says("kani-name", other, &[]);
    assert!(said.contains("kani-tests/crates/a/src/draw/kani_k2.rs"), "{said}");
}

#[test]
fn a_declaration_whose_file_is_not_there_is_named() {
    let gone = "#[cfg(kani)]\n#[path = \"../../../kani-tests/crates/a/src/draw/kani_gone.rs\"]\nmod kani_gone;\n";
    let said = says("gone", gone, &[]);
    assert!(said.contains("names kani-tests/crates/a/src/draw/kani_gone.rs, which is not a file"), "{said}");
}

#[test]
fn an_item_after_a_declaration_is_out_of_place() {
    let said = says("last", &format!("{TESTS}\nfn late() {{}}\n"), &[]);
    assert!(said.contains("the declarations are not last: a fn at line 5 follows them"), "{said}");
}

#[test]
fn a_declaration_inside_an_inline_module_is_named() {
    let said = says("inline", "pub mod zip {\n    #[cfg(test)]\n    mod tests;\n}\n", &[]);
    assert!(said.contains("inside an inline module"), "{said}");
}

#[test]
fn a_test_module_of_any_name_mirrors_to_a_file_of_that_name() {
    let fault = "#[cfg(test)]\n#[path = \"../../../unit-tests/crates/a/src/draw/fault.rs\"]\nmod fault;\n";
    assert_eq!(says("test-name", &format!("{TESTS}{fault}"), &[("unit-tests/crates/a/src/draw/fault.rs", "")]), "");
    let said = says("test-name-path", "#[cfg(test)]\nmod words_tests;\n", &[]);
    assert!(said.contains("`mod words_tests;` must be declared with `#[path = \"../../../unit-tests/crates/a/src/draw/words_tests.rs\"]`"), "{said}");
}

#[test]
fn only_the_crate_root_declares_test_support() {
    let line = "#[cfg(any(test, feature = \"test-support\"))]\n#[path = \"../../../unit-tests/crates/a/test_support.rs\"]\npub mod test_support;\n";
    let root = Tree::new("support", &[("crates/a/src/lib.rs", line), ("unit-tests/crates/a/test_support.rs", "")]);
    assert_eq!(check(&root.repo()), []);
    let said = says("support-elsewhere", line, &[]);
    assert!(said.contains("only the crate root"), "{said}");
}

#[test]
fn a_module_that_ships_is_no_declaration_of_tests() {
    let text = "#[cfg(any(windows, test))]\nmod win;\nfn f() {}\n";
    assert_eq!(says("shipped", text, &[("crates/a/src/draw/win.rs", "")]), "");
}
