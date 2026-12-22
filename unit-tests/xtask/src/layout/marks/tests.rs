//! What the gated attributes of a file gate, each once, with the lines of the inline modules.

use super::{Gated, Mark, of};
use crate::layout::gate::Gate;

fn marks(text: &str) -> Vec<Mark> {
    of(text).unwrap().marks
}

fn mark(gate: Gate, what: Gated, line: usize) -> Mark {
    Mark { gate, what, line }
}

fn module(name: &str, lines: usize) -> Gated {
    Gated::Module { name: name.to_owned(), lines }
}

#[test]
fn an_inline_module_is_one_mark_with_its_lines_and_nothing_inside_it_counts() {
    let text = "fn f() {}\n\n#[cfg(test)]\nmod tests {\n    #[test]\n    fn t() {}\n}\n";
    assert_eq!(marks(text), [mark(Gate::Test, module("tests", 5), 3)]);
    let kani = "#[cfg(kani)]\nmod kani_proofs {\n    #[kani::proof]\n    fn p() {}\n}\n";
    assert_eq!(marks(kani), [mark(Gate::Kani, module("kani_proofs", 5), 1)]);
}

#[test]
fn a_declaration_is_told_apart_from_an_item() {
    let text = "#[cfg(test)]\n#[path = \"x.rs\"]\npub(crate) mod tests;\n#[cfg(test)]\nfn probe() {}\n";
    assert_eq!(marks(text), [mark(Gate::Test, Gated::Declaration, 1), mark(Gate::Test, Gated::Item, 4)]);
}

#[test]
fn a_field_a_statement_and_a_use_of_a_test_build_count_once_each() {
    let text = "#[cfg(test)]\n#[allow(unused)]\nuse a::B;\nstruct S {\n    #[cfg(test)]\n    probe: usize,\n}\nfn f() {\n    #[cfg(test)]\n    probe();\n}\n";
    let found = marks(text);
    assert_eq!(found.iter().map(|m| m.line).collect::<Vec<_>>(), [1, 5, 9]);
    assert!(found.iter().all(|m| m.gate == Gate::Test && m.what == Gated::Item), "{found:?}");
}

#[test]
fn a_test_attribute_outside_a_module_is_test_code() {
    assert_eq!(marks("#[test]\nfn t() {}\n"), [mark(Gate::Test, Gated::Item, 1)]);
    assert_eq!(marks("#[cfg_attr(test, derive(Debug))]\nstruct S;\n"), [mark(Gate::Test, Gated::Item, 1)]);
}

#[test]
fn a_shipped_attribute_and_a_quoted_or_commented_one_gate_nothing() {
    let text = "// #[cfg(test)]\nconst A: &str = \"#[cfg(test)] mod x {}\";\n#[cfg(not(test))]\nfn f() {}\n#[cfg(any(windows, test))]\nfn g() {}\n/* #[test] */\n";
    assert_eq!(marks(text), []);
}

#[test]
fn an_inner_attribute_gates_the_file_only_at_its_top() {
    assert_eq!(of("#![cfg(test)]\nfn f() {}\n").unwrap().file, Some(Gate::Test));
    assert_eq!(of("#![cfg(kani)]\n").unwrap().file, Some(Gate::Kani));
    assert_eq!(of("mod m {\n    #![cfg(test)]\n}\n").unwrap().file, None);
    assert_eq!(of("#![forbid(unsafe_code)]\n").unwrap().file, None);
}

#[test]
fn an_attribute_or_a_module_that_does_not_close_is_an_error() {
    for text in ["#[cfg(test\n", "#[cfg(test)]\nmod m {\n"] {
        assert!(of(text).unwrap_err().contains("do not balance"), "{text}");
    }
}
