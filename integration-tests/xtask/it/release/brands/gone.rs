//! `cargo xtask brands` on this repository: an entry of a list for a file that is gone is refused, and the public tree, which is made without some of
//! those files, is let off.

use xtask::release::brands::gone::{LISTS, List, check};

const LIST: &[(&str, &str)] = &[("README.md", "the words"), ("docs/gone.md", "other words")];

/// The files of a tree that is this repository's own, with `others`.
fn private_tree(others: &[&str]) -> Vec<String> {
    ["public/AGENTS.md"].iter().chain(others).map(|file| (*file).to_owned()).collect()
}

#[test]
fn an_entry_for_a_file_that_is_gone_is_refused_with_its_list_its_file_and_its_text() {
    let lists: [List<'_>; 1] = [("PRODUCT_USES", LIST)];
    let error = check(&private_tree(&["README.md"]), &lists).unwrap_err();
    assert!(error.contains("PRODUCT_USES: docs/gone.md is not a file of the tree (its entry allows \"other words\")"), "{error}");
    assert!(error.contains("1 entries are for a file that is gone"), "{error}");
    assert!(!error.contains("README.md"), "{error}");
    check(&private_tree(&["README.md", "docs/gone.md"]), &lists).unwrap();
}

#[test]
fn a_tree_without_the_files_of_this_repository_alone_passes() {
    let lists: [List<'_>; 1] = [("PRODUCT_USES", LIST)];
    let public: Vec<String> = vec!["README.md".to_owned()];
    check(&public, &lists).unwrap();
}

/// Each list of the scan names files that are there.
#[test]
fn no_entry_of_a_list_of_the_scan_is_for_a_file_that_is_gone() {
    let files = xtask::repo_files(&xtask::root()).unwrap();
    assert_eq!(LISTS.map(|(list, _)| list), ["PRODUCT_USES", "NAME_EXCEPTIONS", "WRONG_DOMAIN_EXCEPTIONS"]);
    check(&files, &LISTS).unwrap();
}
