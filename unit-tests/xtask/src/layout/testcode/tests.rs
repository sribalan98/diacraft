//! Test and proof code in logic files, and the totals a move into the trees counts.

use super::check;
use crate::layout::ratchet::Check;
use crate::test_support::Tree;

#[test]
fn inline_modules_and_items_of_a_test_or_proof_build_are_counted_per_file() {
    let logic = "#[cfg(test)]\nfn probe() {}\n#[cfg(feature = \"test-support\")]\nfn seam() {}\n\
                 #[cfg(test)]\nmod tests {\n    #[test]\n    fn t() {}\n}\n#[cfg(kani)]\nmod kani_proofs {}\n";
    let tree = Tree::new(
        "code",
        &[
            ("crates/a/src/lib.rs", logic),
            ("crates/a/src/clean.rs", "#[cfg(test)]\n#[path = \"x.rs\"]\nmod tests;\n#[cfg(not(test))]\nfn f() {}\n"),
            ("crates/a/src/draw/tests.rs", "#[cfg(test)]\nfn helper() {}\n"),
        ],
    );
    let found = check(&tree.repo());
    assert_eq!((found.inline_tests, found.inline_test_files, found.inline_test_lines), (1, 1, 5));
    assert_eq!((found.inline_kani, found.inline_kani_lines, found.items), (1, 2, 2));
    assert_eq!(found.findings.len(), 1);
    let finding = found.findings.first().unwrap();
    assert_eq!((finding.check, finding.path.as_str(), finding.count), (Check::TestCode, "crates/a/src/lib.rs", 4));
    assert!(finding.what.contains("an inline test module `tests` (line 5)"), "{}", finding.what);
    assert!(finding.what.contains("an inline Kani module `kani_proofs` (line 10)"), "{}", finding.what);
    assert!(finding.what.contains("an item of a test build alone (line 1)"), "{}", finding.what);
}

#[test]
fn a_file_that_cannot_be_read_is_a_finding() {
    let tree = Tree::new("unbalanced", &[("crates/a/src/lib.rs", "#[cfg(test)]\nmod m {\n")]);
    let found = check(&tree.repo());
    assert_eq!(found.findings.len(), 1);
    assert!(found.findings.first().unwrap().what.contains("do not balance"));
}
