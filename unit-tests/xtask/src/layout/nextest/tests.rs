//! The filters of nextest against the tests of a made-up tree.

use super::{check, refusal};
use crate::layout::checks::Mode;
use crate::test_support::Tree;

/// A tree of two packages whose configuration holds one override with `filter`, which starts on line 6.
fn tree(name: &str, filter: &str) -> Tree {
    let config = format!("[profile.default]\nretries = 0\n\n[[profile.default.overrides]]\nfilter = '''\n{filter}\n'''\ntest-group = \"g\"\n");
    Tree::new(
        name,
        &[
            (".config/nextest.toml", &config),
            ("crates/a/Cargo.toml", "[package]\nname = \"a-kit\"\n"),
            ("crates/a/src/lib.rs", "mod m;\n"),
            ("crates/a/src/m.rs", "#[cfg(test)]\n#[path = \"../../../unit-tests/crates/a/src/m/tests.rs\"]\nmod tests;\n"),
            ("unit-tests/crates/a/src/m/tests.rs", "#[test]\nfn it_moves() {}\nmod deep {\n    #[test]\n    #[ignore]\n    fn it_rests() {}\n}\n"),
            ("integration-tests/crates/a/it/main.rs", "mod hostile;\n"),
            ("integration-tests/crates/a/it/hostile.rs", "proptest! {\n    #[test]\n    fn cells_a_million(n in 0..2) {}\n}\n"),
            ("crates/b/Cargo.toml", "[package]\nname = \"b-kit\"\n"),
            ("crates/b/src/lib.rs", "#[test]\nfn it_is_in_b() {}\nfn not_a_test() {}\n"),
        ],
    )
}

fn unmatched(name: &str, filter: &str) -> Vec<String> {
    let tree = tree(name, filter);
    check(tree.root(), &tree.repo()).unwrap()
}

#[test]
fn every_term_that_names_a_test_of_the_tree_passes() {
    let filter = "test(=m::tests::it_moves) | test(=m::tests::deep::it_rests) | (package(a-kit) & test(/^hostile::cells_/)) |\n\
                  test(/it_is_in_b$/) | test(/is_in/) | test(/^it_is_in_b$/) | package(b-kit)";
    assert_eq!(unmatched("named", filter), Vec::<String>::new());
}

#[test]
fn a_term_that_matches_nothing_is_named_with_its_line() {
    let found = unmatched("moved", "test(=m::tests::it_moves) |\ntest(=tests::it_moves) |\ntest(=not_a_test) | test(/^cells_/)");
    let expected = [
        ".config/nextest.toml:7: `test(=tests::it_moves)` matches no test of the tree",
        ".config/nextest.toml:8: `test(=not_a_test)` matches no test of the tree",
        ".config/nextest.toml:8: `test(/^cells_/)` matches no test of the tree",
    ];
    assert_eq!(found, expected);
}

#[test]
fn a_term_counts_only_the_tests_of_the_package_it_is_narrowed_to() {
    let found = unmatched("narrowed", "package(a-kit) & (test(=it_is_in_b) | test(/^hostile::/))");
    assert_eq!(found, [".config/nextest.toml:6: `test(=it_is_in_b)` matches no test of the tree"]);
}

#[test]
fn a_package_that_is_not_in_the_tree_matches_nothing() {
    let found = unmatched("gone", "package(c-kit)");
    assert_eq!(found, [".config/nextest.toml:6: `package(c-kit)` matches no test of the tree"]);
}

#[test]
fn a_filter_the_check_cannot_read_fails_with_its_line() {
    let unread = [
        ("kind", "kind(lib)"),
        ("expression", "test(/a.*b/)"),
        ("part", "test(it_moves)"),
        ("not", "not package(a-kit)"),
        ("open", "(package(a-kit)"),
    ];
    for (name, expression) in unread {
        let tree = tree(name, &format!("package(a-kit) |\n{expression}"));
        let error = check(tree.root(), &tree.repo()).unwrap_err();
        assert_eq!(error, format!(".config/nextest.toml:7: cannot read the filter from `{expression}`"), "{name}");
    }
}

#[test]
fn a_tree_without_the_configuration_has_no_term_to_match() {
    let tree = Tree::new("unconfigured", &[("crates/a/Cargo.toml", "[package]\nname = \"a-kit\"\n"), ("crates/a/src/lib.rs", "")]);
    assert_eq!(check(tree.root(), &tree.repo()), Ok(Vec::new()));
}

#[test]
fn deny_fails_on_a_term_that_matches_nothing_and_a_report_does_not() {
    let found = [".config/nextest.toml:7: `test(=x)` matches no test of the tree".to_owned()];
    assert_eq!(refusal(Mode::Report, &found), Ok(()));
    assert_eq!(refusal(Mode::Deny, &[]), Ok(()));
    let error = refusal(Mode::Deny, &found).unwrap_err();
    assert!(error.contains("nextest.toml:7: `test(=x)`"), "{error}");
}
