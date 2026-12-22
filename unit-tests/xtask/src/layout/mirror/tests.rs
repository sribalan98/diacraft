//! The two mirrored trees: what belongs in them, what compiles there and where it sits.

use super::check;
use crate::test_support::Tree;

const DRAW_TESTS: &str = "#[cfg(test)]\n#[path = \"../../../unit-tests/crates/a/src/draw/tests.rs\"]\nmod tests;\n";

/// What the check says of the tree of `files`.
fn says(name: &str, files: &[(&str, &str)]) -> String {
    let found = check(&Tree::new(name, files).repo());
    found.iter().map(|f| format!("{}: {}", f.path, f.what)).collect::<Vec<_>>().join("\n")
}

#[test]
fn a_test_or_proof_file_among_the_sources_belongs_in_its_tree() {
    let said = says(
        "among",
        &[
            ("crates/a/src/lib.rs", "mod draw;\n#[cfg(kani)]\nmod laws;\n"),
            ("crates/a/src/draw.rs", "#[cfg(test)]\nmod tests;\n"),
            ("crates/a/src/draw/tests.rs", ""),
            ("crates/a/src/laws.rs", ""),
            ("crates/a/tests/it/main.rs", ""),
            ("crates/testkit/src/lib.rs", ""),
        ],
    );
    assert_eq!(
        said,
        "crates/a/src/draw/tests.rs: belongs under unit-tests/, at the mirror path of the source file that declares it\n\
         crates/a/src/laws.rs: belongs under kani-tests/, at the mirror path of the source file that declares it"
    );
}

#[test]
fn a_file_at_its_mirror_and_the_topic_files_it_declares_pass() {
    let said = says(
        "good",
        &[
            ("crates/a/src/draw.rs", DRAW_TESTS),
            ("unit-tests/crates/a/src/draw/tests.rs", "mod topic;\n"),
            ("unit-tests/crates/a/src/draw/topic.rs", "mod deeper;\n"),
            ("unit-tests/crates/a/src/draw/topic/deeper.rs", ""),
            ("unit-tests/crates/a/src/draw/vectors.tsv", ""),
        ],
    );
    assert_eq!(said, "");
}

#[test]
fn a_tree_file_that_nothing_declares_is_named() {
    let said = says("orphan", &[("crates/a/src/draw.rs", ""), ("unit-tests/crates/a/src/draw/tests.rs", "")]);
    assert_eq!(said, "unit-tests/crates/a/src/draw/tests.rs: no source file declares it, so nothing compiles it");
}

#[test]
fn a_data_file_in_a_folder_with_no_source_behind_it_is_named() {
    let said = says("orphan-folder", &[("crates/a/src/draw.rs", ""), ("kani-tests/crates/a/src/gone/vectors.tsv", "")]);
    assert_eq!(said, "kani-tests/crates/a/src/gone/vectors.tsv: no source file is behind its folder");
}

#[test]
fn a_test_file_must_not_take_the_name_of_a_module_beside_it() {
    let said = says(
        "collision",
        &[
            ("crates/a/src/draw.rs", DRAW_TESTS),
            ("crates/a/src/draw/beside.rs", ""),
            ("unit-tests/crates/a/src/draw/tests.rs", "mod beside;\n"),
            ("unit-tests/crates/a/src/draw/beside.rs", ""),
        ],
    );
    assert_eq!(said, "unit-tests/crates/a/src/draw/beside.rs: takes the name of the module crates/a/src/draw/beside.rs, whose folder it would share");
}

#[test]
fn a_file_in_the_folder_of_another_source_is_named_with_both() {
    let said = says(
        "other-folder",
        &[
            ("crates/a/src/draw.rs", DRAW_TESTS),
            ("crates/a/src/draw/beside.rs", ""),
            ("unit-tests/crates/a/src/draw/tests.rs", "mod helpers;\n#[path = \"beside/x.rs\"]\nmod x;\n"),
            ("unit-tests/crates/a/src/draw/helpers.rs", ""),
            ("unit-tests/crates/a/src/draw/beside/x.rs", ""),
        ],
    );
    assert_eq!(
        said,
        "unit-tests/crates/a/src/draw/beside/x.rs: sits in the mirror folder of crates/a/src/draw/beside.rs, but crates/a/src/draw.rs declares it"
    );
}

#[test]
fn the_shared_helpers_of_a_crate_sit_beside_its_mirror() {
    let lib = "#[cfg(test)]\n#[path = \"../../../unit-tests/crates/a/test_support.rs\"]\nmod test_support;\n";
    let said = says(
        "support",
        &[
            ("crates/a/src/lib.rs", lib),
            ("unit-tests/crates/a/test_support.rs", "#[path = \"test_support/pen.rs\"]\nmod pen;\n"),
            ("unit-tests/crates/a/test_support/pen.rs", ""),
        ],
    );
    assert_eq!(said, "");
}
