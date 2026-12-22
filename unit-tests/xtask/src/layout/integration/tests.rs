//! The integration tests of a crate: their place, their manifest lines, their folders and their modules.

use super::check;
use crate::test_support::Tree;

const BARE: &str = "[package]\nname = \"a\"\n";
const MOVED: &str = "[package]\nname = \"a\"\nautotests = false\n\n[[test]]\nname = \"it\"\npath = \"../../integration-tests/crates/a/it/main.rs\"\n";

/// What the check says of the tree of `files`.
fn says(name: &str, files: &[(&str, &str)]) -> String {
    let tree = Tree::new(name, files);
    let found = check(tree.root(), &tree.repo());
    found.iter().map(|f| format!("{}: {}", f.path, f.what)).collect::<Vec<_>>().join("\n")
}

#[test]
fn tests_under_the_crate_belong_in_the_tree_and_its_manifest_must_say_so() {
    let said = says("old", &[("crates/a/Cargo.toml", BARE), ("crates/a/tests/it/main.rs", ""), ("crates/a/tests/it/x.rs", "")]);
    assert!(said.contains("crates/a/tests/it/main.rs: belongs under integration-tests/crates/a/it/"), "{said}");
    assert!(said.contains("crates/a/tests/it/x.rs: belongs under"), "{said}");
    assert!(said.contains("crates/a/Cargo.toml: needs `autotests = false`"), "{said}");
    assert!(said.contains("`path = \"../../integration-tests/crates/a/it/main.rs\"`"), "{said}");
}

#[test]
fn a_crate_without_integration_tests_needs_no_manifest_lines() {
    assert_eq!(says("none", &[("crates/a/Cargo.toml", BARE), ("crates/a/src/lib.rs", "")]), "");
}

#[test]
fn a_tree_with_its_manifest_and_every_module_declared_passes() {
    let said = says(
        "good",
        &[
            ("crates/a/Cargo.toml", MOVED),
            ("integration-tests/crates/a/it/main.rs", "mod draw;\n"),
            ("integration-tests/crates/a/it/draw.rs", "mod beside;\n"),
            ("integration-tests/crates/a/it/draw/beside.rs", ""),
            ("integration-tests/crates/a/proptest-regressions/draw/beside.txt", ""),
        ],
    );
    assert_eq!(said, "");
}

#[test]
fn a_manifest_in_xtask_climbs_one_folder() {
    let manifest = "[package]\nautotests = false\n[[test]]\nname = \"it\"\npath = \"../integration-tests/xtask/it/main.rs\"\n";
    assert_eq!(says("xtask", &[("xtask/Cargo.toml", manifest), ("integration-tests/xtask/it/main.rs", "")]), "");
}

#[test]
fn a_file_no_module_declares_and_a_binary_without_its_root_are_named() {
    let unreached = says(
        "unreached",
        &[("crates/a/Cargo.toml", MOVED), ("integration-tests/crates/a/it/main.rs", ""), ("integration-tests/crates/a/it/lost.rs", "")],
    );
    assert_eq!(unreached, "integration-tests/crates/a/it/lost.rs: is declared by no module, so it is never compiled");
    let rootless = says("rootless", &[("crates/a/Cargo.toml", MOVED), ("integration-tests/crates/a/it/x.rs", "")]);
    assert!(rootless.contains("integration-tests/crates/a/it/main.rs: is missing"), "{rootless}");
}

#[test]
fn a_file_outside_it_and_a_tree_of_no_crate_are_named() {
    let said = says(
        "misplaced",
        &[
            ("crates/a/Cargo.toml", MOVED),
            ("integration-tests/crates/a/it/main.rs", ""),
            ("integration-tests/crates/a/stray.rs", ""),
            ("integration-tests/crates/b/it/main.rs", ""),
        ],
    );
    assert!(said.contains("integration-tests/crates/a/stray.rs: belongs under integration-tests/crates/a/it/"), "{said}");
    assert!(said.contains("integration-tests/crates/b/it/main.rs: mirrors no crate"), "{said}");
}

#[test]
fn a_folder_of_more_than_25_test_files_must_be_grouped() {
    let names: Vec<String> = (0..25).map(|n| format!("integration-tests/crates/a/it/draw/t{n}.rs")).collect();
    let modules: String = (0..25).map(|n| format!("#[path = \"t{n}.rs\"]\nmod t{n};\n")).collect();
    let mut files = vec![
        ("crates/a/Cargo.toml", MOVED),
        ("integration-tests/crates/a/it/main.rs", "#[path = \"draw/all.rs\"]\nmod all;\n"),
        ("integration-tests/crates/a/it/draw/all.rs", modules.as_str()),
    ];
    files.extend(names.iter().map(|n| (n.as_str(), "")));
    let at_limit = says("at-limit", &files);
    assert!(at_limit.contains("integration-tests/crates/a/it/draw: holds 26 files, more than 25"), "25 and all.rs are 26: {at_limit}");
    files.pop();
    assert_eq!(says("under-limit", &files), "");
}
