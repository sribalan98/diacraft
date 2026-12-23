//! `cargo xtask licenses`: an entry of a list of `policy.rs` whose crate is in none of the builds is stale, and only the files together can tell.

use xtask::release::licenses::assemble::{Assembly, Entry};
use xtask::release::licenses::entries_of_crates_in_no_build;
use xtask::release::licenses::policy::listed_crates;

/// The notices of one file that holds the crates `names`.
pub(super) fn holding(names: &[&str]) -> Assembly {
    let entries = names
        .iter()
        .map(|name| Entry {
            name: (*name).to_owned(),
            version: "1.0.0".to_owned(),
            expression: "MIT".to_owned(),
            chosen: Vec::new(),
            link: String::new(),
            notes: Vec::new(),
            texts: Vec::new(),
            used_in: Vec::new(),
        })
        .collect();
    Assembly { entries, ..Assembly::default() }
}

#[test]
fn a_crate_that_a_list_names_and_no_file_holds_is_named_with_its_list() {
    let listed: Vec<&str> = listed_crates().iter().map(|(_, krate)| *krate).collect();
    let (first, rest) = listed.split_at(1);
    // The first is in one file and the rest in another: each is in a build.
    assert_eq!(entries_of_crates_in_no_build([&holding(first), &holding(rest)]), Vec::<String>::new());
    let said = entries_of_crates_in_no_build([&holding(rest)]);
    assert_eq!(said, [format!("xtask/src/release/licenses/policy.rs: NATIVE_CODE names {}, which is in no build: remove the entry", first[0])]);
}

#[test]
fn every_list_of_crates_is_looked_at() {
    let said = entries_of_crates_in_no_build([&Assembly::default()]);
    for list in ["NATIVE_CODE", "SKIPPED_FILES", "LISTED_FILES"] {
        assert!(said.iter().any(|line| line.contains(&format!("{list} names "))), "{list}: {said:?}");
    }
}
