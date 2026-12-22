//! Which attributes keep their item for a test or a Kani build alone.

use super::{Gate, added, of, stronger};
use crate::code::i18n::source::tokens;

fn gate(attribute: &str) -> Option<Gate> {
    of(&tokens(attribute).0)
}

#[test]
fn a_predicate_that_can_hold_in_no_shipped_build_is_a_gate() {
    for predicate in
        ["cfg(test)", "cfg(all(test, target_os = \"linux\"))", "cfg(any(test, feature = \"test-support\"))", "cfg(feature = \"test-support\")"]
    {
        assert_eq!(gate(predicate), Some(Gate::Test), "{predicate}");
    }
    assert_eq!(gate("cfg(any(test, kani))"), Some(Gate::Test));
    for predicate in ["cfg(kani)", "cfg(all(kani, unix))", "kani::proof", "kani::proof_for_contract(f)"] {
        assert_eq!(gate(predicate), Some(Gate::Kani), "{predicate}");
    }
    assert_eq!(gate("test"), Some(Gate::Test));
}

#[test]
fn a_predicate_that_a_shipped_build_may_meet_is_no_gate() {
    for predicate in [
        "cfg(not(test))",
        "cfg(any(windows, test))",
        "cfg(not(feature = \"test-support\"))",
        "cfg(all(not(feature = \"test-support\"), not(target_arch = \"wasm32\")))",
        "cfg(feature = \"portable-maths\")",
        "cfg(unix)",
        "cfg(any(not(test), kani))",
        "derive(Debug)",
        "cfg_attr(test, derive(Debug))",
    ] {
        assert_eq!(gate(predicate), None, "{predicate}");
    }
}

#[test]
fn a_cfg_attr_adds_its_attributes_in_a_test_build_alone() {
    let attribute = |text: &str| added(&tokens(text).0);
    assert_eq!(attribute("cfg_attr(test, derive(Debug))"), Some(Gate::Test));
    assert_eq!(attribute("cfg_attr(not(test), allow(dead_code))"), None);
    assert_eq!(attribute("cfg(test)"), None);
}

#[test]
fn a_kani_gate_is_the_stronger_one() {
    assert_eq!(stronger(Some(Gate::Test), Some(Gate::Kani)), Some(Gate::Kani));
    assert_eq!(stronger(None, Some(Gate::Test)), Some(Gate::Test));
    assert_eq!(stronger(None, None), None);
}

#[test]
fn a_predicate_nested_without_end_is_read_only_so_deep() {
    let nested = format!("cfg({}test{})", "all(".repeat(10_000), ")".repeat(10_000));
    assert_eq!(gate(&nested), None);
}
