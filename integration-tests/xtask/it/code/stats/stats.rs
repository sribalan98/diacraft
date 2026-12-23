//! `cargo xtask stats`: tests and lines of Rust per crate.

use std::path::Path;

use xtask::code::stats::{Counts, count_tests, crate_counts};

/// The Rust files under `dir` that count as the crate's own, and their lines: nested fuzz workspaces, build output and Kani module files are
/// left out.
fn files_and_lines(dir: &Path) -> (usize, usize) {
    let c = crate_counts(dir, dir);
    (c.files, c.lines)
}

#[test]
fn counts_attributes_and_proptest_blocks() {
    let src = "#[test]\nfn a() {}\n// #[test] commented\n    #[test]\nfn b() {}\nproptest! {\n}\n";
    assert_eq!(count_tests(src), (2, 1));
}

/// A Kani harness file is not part of the crate that ships: its lines and files are not counted.
#[test]
fn a_kani_harness_file_is_not_counted() {
    let dir = crate::TempDir::new("stats-kani");
    dir.write("src/lib.rs", "pub fn a() {}\npub fn b() {}\n");
    dir.write("src/kani_proofs.rs", "#[kani::proof]\nfn p() {}\n#[kani::proof]\nfn q() {}\n");
    dir.write("src/other_proofs.rs", "fn r() {}\n");
    assert_eq!(files_and_lines(dir.path()), (2, 3), "lib.rs and other_proofs.rs only");
}

/// The same for a harness file under `kani-tests/`, which the tree of the harness files holds.
#[test]
fn a_kani_harness_file_under_kani_tests_is_not_counted() {
    let dir = crate::TempDir::new("stats-kani-tests");
    dir.write("src/lib.rs", "pub fn a() {}\n");
    dir.write("kani-tests/crates/x/src/lib/kani_proofs.rs", "#[kani::proof]\nfn p() {}\n");
    assert_eq!(files_and_lines(dir.path()), (1, 1));
}

/// A folder named `target` holds sources unless it carries `CACHEDIR.TAG`, the mark of a Cargo build folder.
#[test]
fn a_source_folder_named_target_is_counted_and_a_build_folder_is_not() {
    let dir = crate::TempDir::new("stats-target");
    dir.write("src/lib.rs", "pub fn a() {}\n");
    dir.write("src/target/a.rs", "pub fn b() {}\n");
    dir.write("target/CACHEDIR.TAG", "Signature: 8a477f597d28d172789f06886806bc55\n");
    dir.write("target/debug/build.rs", "pub fn build() {}\n");
    assert_eq!(files_and_lines(dir.path()), (2, 2), "src/lib.rs and src/target/a.rs only");
}

/// A crate's row counts the files of the three root test trees that mirror its folder, and no Kani module file, whatever its name: a harness file, a
/// module behind `#[cfg(kani)]` under `src` or in `kani-tests/`, or a file such a module declares.
#[test]
fn a_crate_counts_its_trees_and_no_kani_module_file() {
    let dir = crate::TempDir::new("stats-trees");
    let lib = concat!(
        "pub fn a() {}\n",
        "mod plain;\n",
        "#[cfg(test)]\n",
        "#[path = \"../../../unit-tests/crates/x/src/lib/tests.rs\"]\n",
        "mod tests;\n",
        "#[cfg(kani)]\n",
        "#[path = \"../../../kani-tests/crates/x/src/lib/kani_proofs.rs\"]\n",
        "mod kani_proofs;\n",
        "#[cfg(kani)]\n",
        "mod kani_k1;\n",
    );
    dir.write("crates/x/src/lib.rs", lib);
    dir.write("crates/x/src/plain.rs", "pub fn b() {}\n");
    dir.write("crates/x/src/kani_k1.rs", "mod helper;\n#[kani::proof]\nfn p() {}\n");
    dir.write("crates/x/src/kani_k1/helper.rs", "pub fn h() {}\n");
    dir.write("unit-tests/crates/x/src/lib/tests.rs", "#[test]\nfn a() {}\n#[test]\nfn b() {}\n");
    dir.write("integration-tests/crates/x/it/main.rs", "#[test]\nfn c() {}\nproptest! {\n}\n");
    dir.write("kani-tests/crates/x/src/lib/kani_proofs.rs", "#[kani::proof]\nfn q() {}\n");
    // A tree mirrors source folders, so a folder there may be named as a build folder is.
    dir.write("unit-tests/crates/x/src/target/tests.rs", "#[test]\nfn d() {}\n");
    dir.write("unit-tests/crates/y/src/lib/tests.rs", "#[test]\nfn other_crate() {}\n");
    let counts = crate_counts(dir.path(), &dir.path().join("crates/x"));
    assert_eq!(counts, Counts { files: 5, lines: lib.lines().count() + 1 + 4 + 4 + 2, tests: 4, proptests: 1 });
}
