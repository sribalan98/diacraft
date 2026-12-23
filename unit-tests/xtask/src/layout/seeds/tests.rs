//! Seed files and the persistence that the `proptest!` blocks of unit tests name.

use super::{check, test_file_of};
use crate::test_support::Tree;

const NAMED: &str = "proptest! {\n    #![proptest_config(ProptestConfig { failure_persistence: Some(Box::new(FileFailurePersistence::WithSource(\"proptest-regressions\"))), ..ProptestConfig::default() })]\n    #[test]\n    fn t(a in 0..3) {}\n}\n";
const BARE: &str = "proptest! {\n    #[test]\n    fn t(a in 0..3) {}\n}\n";

fn says(name: &str, files: &[(&str, &str)]) -> Vec<(String, usize)> {
    check(&Tree::new(name, files).repo()).into_iter().map(|f| (f.path, f.count)).collect()
}

#[test]
fn each_seed_file_has_the_test_file_it_keeps_seeds_for() {
    for (seed, test) in [
        ("crates/a/tests/proptest-regressions/props.txt", "crates/a/tests/it/props.rs"),
        ("crates/a/proptest-regressions/x/y.txt", "crates/a/src/x/y.rs"),
        ("integration-tests/crates/a/proptest-regressions/draw/p.txt", "integration-tests/crates/a/it/draw/p.rs"),
        ("unit-tests/crates/a/src/x/tests.proptest-regressions", "unit-tests/crates/a/src/x/tests.rs"),
    ] {
        assert_eq!(test_file_of(seed).as_deref(), Some(test), "{seed}");
    }
    assert_eq!(test_file_of("crates/a/src/lib.rs"), None);
}

#[test]
fn a_seed_file_without_its_test_file_is_named() {
    let found = says(
        "seed",
        &[
            ("crates/a/tests/proptest-regressions/gone.txt", ""),
            ("crates/a/tests/proptest-regressions/kept.txt", ""),
            ("crates/a/tests/it/kept.rs", ""),
        ],
    );
    assert_eq!(found, [("crates/a/tests/proptest-regressions/gone.txt".to_owned(), 1)]);
}

#[test]
fn a_unit_test_block_must_name_its_seed_file_beside_the_test_file() {
    let two = format!("{BARE}{BARE}{NAMED}");
    let found = says(
        "blocks",
        &[
            ("unit-tests/crates/a/src/x/tests.rs", two.as_str()),
            ("crates/a/src/y/tests.rs", BARE),
            ("crates/a/src/z.rs", BARE),
            ("crates/a/src/w.rs", NAMED),
            ("crates/a/tests/it/p.rs", BARE),
            ("integration-tests/crates/a/it/p.rs", BARE),
        ],
    );
    assert_eq!(
        found,
        [("crates/a/src/y/tests.rs".to_owned(), 1), ("crates/a/src/z.rs".to_owned(), 1), ("unit-tests/crates/a/src/x/tests.rs".to_owned(), 2),]
    );
}

#[test]
fn a_block_that_names_another_folder_is_named() {
    let elsewhere = NAMED.replace("\"proptest-regressions\"", "\"seeds\"");
    assert_eq!(says("elsewhere", &[("crates/a/src/x.rs", elsewhere.as_str())]).len(), 1);
}
