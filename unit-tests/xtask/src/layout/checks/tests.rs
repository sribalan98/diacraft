//! The command: its arguments, what each check finds in one made-up tree, and that `--deny` fails on a finding no list holds.

use std::path::Path;

use super::{Mode, conclude, gather, request, run};
use crate::code::sizes::findings;
use crate::layout::ratchet::Check;
use crate::test_support::Tree;

const USAGE: &str = "usage";

const SIZES_LIST: &str = "xtask/src/layout/exceptions/size-logic.tsv";

/// What `sizes --deny` makes of `list` in a tree of a short logic file and one of 700 lines.
fn denied(name: &str, list: &str) -> Result<(), String> {
    let long = "fn f() {}\n".repeat(700);
    let tree = Tree::new(name, &[(SIZES_LIST, list), ("crates/a/src/short.rs", "fn f() {}\n"), ("crates/a/src/long.rs", &long)]);
    conclude(tree.root(), &Check::SIZES, &findings(&tree.repo()), Mode::Deny, "sizes")
}

fn every_check() -> Tree {
    Tree::new(
        "every",
        &[
            ("crates/a/Cargo.toml", "[package]\nname = \"a\"\n"),
            ("crates/a/src/lib.rs", "mod m;\nfn f() {}\nstruct S;\n#[cfg(test)]\nfn probe() {}\n"),
            ("crates/a/src/m/mod.rs", "#[cfg(test)]\nmod tests;\nstruct A;\nstruct B;\nimpl A {}\nimpl B {}\n"),
            ("crates/a/src/m/tests.rs", "proptest! { fn t(a in 0..2) {} }\n"),
            ("crates/a/tests/it/main.rs", ""),
            ("unit-tests/crates/a/src/lib/tests.rs", ""),
        ],
    )
}

#[test]
fn the_arguments_name_the_root_and_one_mode() {
    let here = Path::new("here");
    assert_eq!(request(here, &[], USAGE).unwrap(), (here.to_path_buf(), Mode::Report));
    assert_eq!(request(here, &["--deny"], USAGE).unwrap().1, Mode::Deny);
    assert_eq!(request(here, &["--root", "there", "--shrink"], USAGE).unwrap(), ("there".into(), Mode::Shrink));
    for bad in [&["--deny", "--shrink"][..], &["--root"], &["x"]] {
        assert_eq!(request(here, bad, USAGE).unwrap_err(), USAGE);
    }
}

#[test]
fn each_check_finds_its_own_thing_and_deny_fails_until_the_lists_hold_them() {
    let tree = every_check();
    let (findings, summary) = gather(tree.root(), &tree.repo(), 1).unwrap();
    let mut checks: Vec<Check> = findings.iter().map(|f| f.check).collect();
    checks.sort();
    checks.dedup();
    assert_eq!(checks, Check::LAYOUT, "{findings:?}");
    assert!(summary.contains("objects: 1 handwritten logic files hold two or more"), "{summary}");
    let denied = conclude(tree.root(), &Check::LAYOUT, &findings, Mode::Deny, "layout").unwrap_err();
    assert!(denied.contains("findings are not in the lists of xtask/src/layout/exceptions"), "{denied}");
    assert_eq!(conclude(tree.root(), &Check::LAYOUT, &findings, Mode::Report, "layout"), Ok(()));
    conclude(tree.root(), &Check::LAYOUT, &findings, Mode::Shrink, "layout").unwrap();
    let bare = conclude(tree.root(), &Check::LAYOUT, &findings, Mode::Deny, "layout").unwrap_err();
    assert!(bare.contains("entries of the lists have no reason") && !bare.contains("not in the lists"), "{bare}");
    for check in Check::LAYOUT {
        let Ok(text) = std::fs::read_to_string(tree.root().join(check.list())) else { continue };
        let reasoned: String = text.lines().map(|row| if row.starts_with('#') { format!("{row}\n") } else { format!("{row}\ta reason\n") }).collect();
        std::fs::write(tree.root().join(check.list()), reasoned).unwrap();
    }
    assert_eq!(conclude(tree.root(), &Check::LAYOUT, &findings, Mode::Deny, "layout"), Ok(()));
}

#[test]
fn a_run_on_a_folder_with_too_few_files_fails() {
    let tree = every_check();
    let git = |args: &[&str]| assert!(std::process::Command::new("git").current_dir(tree.root()).args(args).status().unwrap().success());
    git(&["init", "-q"]);
    let error = run(tree.root(), &[], USAGE).unwrap_err();
    assert!(error.contains("fewer than the 2000 files and 40 crates"), "{error}");
}

#[test]
fn deny_passes_on_an_entry_that_is_what_is_found_or_higher() {
    assert_eq!(denied("exact", "crates/a/src/long.rs\t700\ta long file\n"), Ok(()));
    assert_eq!(denied("lowered", "crates/a/src/long.rs\t900\ta long file\n"), Ok(()));
}

/// Such an entry would let the file grow back to its old number with no finding that the list does not hold.
#[test]
fn deny_fails_on_an_entry_with_nothing_found_at_its_path_and_names_shrink() {
    for (name, gone) in [("settled", "crates/a/src/short.rs"), ("absent", "crates/a/src/gone.rs")] {
        let error = denied(name, &format!("crates/a/src/long.rs\t700\ta long file\n{gone}\t800\ta long file\n")).unwrap_err();
        assert!(error.starts_with("sizes: 1 entries of the lists have nothing found at their path"), "{error}");
        assert!(error.contains("`cargo xtask sizes --shrink`"), "{error}");
    }
    let both = denied("both", "crates/a/src/gone.rs\t800\ta long file\n").unwrap_err();
    assert!(both.contains("1 findings are not in the lists of") && both.contains("nothing found"), "{both}");
}

#[test]
fn shrinking_drops_the_entries_that_deny_fails_on() {
    let tree = Tree::new("settle", &[(SIZES_LIST, "crates/a/src/short.rs\t800\ta long file\n"), ("crates/a/src/short.rs", "fn f() {}\n")]);
    let found = findings(&tree.repo());
    conclude(tree.root(), &Check::SIZES, &found, Mode::Deny, "sizes").unwrap_err();
    conclude(tree.root(), &Check::SIZES, &found, Mode::Shrink, "sizes").unwrap();
    assert_eq!(conclude(tree.root(), &Check::SIZES, &found, Mode::Deny, "sizes"), Ok(()));
}

/// An entry with no reason says nothing about why the path may stay, so the list does not hold.
#[test]
fn deny_fails_on_an_entry_with_no_reason_and_names_it() {
    for (name, list) in [("two", "crates/a/src/long.rs\t700\n"), ("empty", "crates/a/src/long.rs\t700\t\n")] {
        let error = denied(name, list).unwrap_err();
        assert!(error.starts_with("sizes: 1 entries of the lists have no reason"), "{name}: {error}");
        assert!(error.contains("size-logic crates/a/src/long.rs"), "{name}: {error}");
    }
}

#[test]
fn shrinking_gives_no_reason_to_an_entry_that_has_none() {
    let tree = Tree::new("bare", &[(SIZES_LIST, "crates/a/src/long.rs\t900\n"), ("crates/a/src/long.rs", &"fn f() {}\n".repeat(700))]);
    let found = findings(&tree.repo());
    conclude(tree.root(), &Check::SIZES, &found, Mode::Shrink, "sizes").unwrap();
    let text = std::fs::read_to_string(tree.root().join(SIZES_LIST)).unwrap();
    assert!(text.ends_with("crates/a/src/long.rs\t700\n"), "{text}");
    let error = conclude(tree.root(), &Check::SIZES, &found, Mode::Deny, "sizes").unwrap_err();
    assert!(error.contains("no reason"), "{error}");
}
