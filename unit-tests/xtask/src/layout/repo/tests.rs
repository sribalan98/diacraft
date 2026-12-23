//! The kinds of the sources, the crates they belong to and the floors on what a read holds.

use super::{Kind, Repo, crate_of, relative_to, tree_of};
use crate::test_support::Tree;

const MANIFEST: &str = "[package]\nname = \"a\"\n";
const TABLE: &str = include_str!("tests.tsv");

fn kind(repo: &Repo, path: &str) -> Kind {
    repo.sources.get(path).unwrap().kind
}

#[test]
fn a_file_of_a_crate_or_of_a_tree_belongs_to_the_crate_it_mirrors() {
    let rows = diacraft_testkit_base::tsv::rows(TABLE);
    assert_eq!(rows.len(), 5);
    for row in rows {
        let (path, folder) = (row.get("path"), row.option("folder"));
        assert_eq!(crate_of(path), folder, "{path}");
    }
    assert_eq!((crate_of("docs/x.rs"), crate_of("crates/a.rs")), (None, None));
    assert_eq!((tree_of("kani-tests/x.rs"), tree_of("crates/a/x.rs")), (Some("kani-tests/"), None));
}

#[test]
fn the_path_of_a_declaration_climbs_one_folder_for_each_folder_of_its_source() {
    assert_eq!(relative_to("crates/a/src/lib.rs", "unit-tests/x.rs"), "../../../unit-tests/x.rs");
    assert_eq!(relative_to("crates/a/src/b/c.rs", "kani-tests/x.rs"), "../../../../kani-tests/x.rs");
    assert_eq!(relative_to("xtask/src/lib.rs", "unit-tests/x.rs"), "../../unit-tests/x.rs");
}

#[test]
fn a_file_that_only_a_test_or_proof_module_loads_takes_its_kind() {
    let tree = Tree::new(
        "kinds",
        &[
            ("crates/a/Cargo.toml", MANIFEST),
            ("crates/a/src/lib.rs", "mod m;\n#[cfg(test)]\nmod fixtures;\n#[cfg(kani)]\nmod laws;\n#[cfg(any(windows, test))]\nmod win;\n"),
            ("crates/a/src/m.rs", "#[cfg(any(test, feature = \"test-support\"))]\n#[path = \"m/seam.rs\"]\npub mod seam;\n"),
            ("crates/a/src/m/seam.rs", "mod deeper;\n"),
            ("crates/a/src/m/deeper.rs", ""),
            ("crates/a/src/fixtures.rs", "mod shapes;\n"),
            ("crates/a/src/fixtures/shapes.rs", ""),
            ("crates/a/src/laws.rs", ""),
            ("crates/a/src/win.rs", ""),
            ("crates/a/src/whole.rs", "#![cfg(test)]\n"),
            ("crates/a/tests/it/main.rs", ""),
            ("crates/testkit/src/lib.rs", ""),
            ("crates/a/src/kani_proofs.rs", ""),
            ("crates/a/fuzz/fuzz_targets/x.rs", ""),
        ],
    );
    let repo = tree.repo();
    for path in ["crates/a/src/fixtures.rs", "crates/a/src/fixtures/shapes.rs", "crates/a/src/m/seam.rs", "crates/a/src/whole.rs"] {
        assert_eq!(kind(&repo, path), Kind::Test, "{path}");
    }
    assert_eq!(kind(&repo, "crates/a/src/m/deeper.rs"), Kind::Test, "a file loaded by #[path] keeps its modules beside it");
    assert_eq!(kind(&repo, "crates/a/src/laws.rs"), Kind::Kani);
    assert_eq!(kind(&repo, "crates/a/src/kani_proofs.rs"), Kind::Kani);
    assert_eq!(kind(&repo, "crates/a/src/win.rs"), Kind::Logic);
    assert_eq!(kind(&repo, "crates/a/src/m.rs"), Kind::Logic);
    assert_eq!(kind(&repo, "crates/a/tests/it/main.rs"), Kind::Test);
    assert_eq!(kind(&repo, "crates/testkit/src/lib.rs"), Kind::Testkit);
    assert!(!repo.sources.contains_key("crates/a/fuzz/fuzz_targets/x.rs"), "fuzz targets are not read");
}

#[test]
fn a_file_that_ships_stays_logic_when_a_test_includes_it_too() {
    let tree = Tree::new(
        "shared",
        &[
            ("crates/a/Cargo.toml", MANIFEST),
            ("crates/a/build.rs", "mod info;\nfn main() {}\n"),
            ("crates/a/info.rs", "mod deeper;\n"),
            ("crates/a/deeper.rs", ""),
            ("crates/a/examples/demo.rs", "mod shared;\n"),
            ("crates/a/examples/shared.rs", ""),
            ("crates/a/tests/it/main.rs", "#[path = \"../../info.rs\"]\nmod info;\n#[path = \"../../examples/shared.rs\"]\nmod shared;\n"),
        ],
    );
    let repo = tree.repo();
    for path in ["crates/a/info.rs", "crates/a/deeper.rs", "crates/a/examples/shared.rs"] {
        assert_eq!(kind(&repo, path), Kind::Logic, "{path}");
    }
}

#[test]
fn a_read_of_too_little_fails() {
    let tree = Tree::new("floor", &[("crates/a/Cargo.toml", MANIFEST), ("crates/a/src/lib.rs", "")]);
    let git = |args: &[&str]| assert!(std::process::Command::new("git").current_dir(tree.root()).args(args).status().unwrap().success());
    git(&["init", "-q"]);
    assert!(Repo::load(tree.root(), 1, 1).is_ok());
    let error = Repo::load(tree.root(), 2, 1).err().unwrap();
    assert!(error.contains("read 1 Rust files and 1 crates, fewer than the 2 files and 1 crates"), "{error}");
    assert!(Repo::load(tree.root(), 1, 2).is_err());
}

#[test]
fn a_source_that_cannot_be_read_is_an_error() {
    let tree = Tree::new("unreadable", &[("crates/a/src/lib.rs", "")]);
    let error = Repo::read(tree.root(), &["crates/a/src/gone.rs".to_owned()]).err().unwrap();
    assert!(error.starts_with("crates/a/src/gone.rs: cannot read"), "{error}");
}
