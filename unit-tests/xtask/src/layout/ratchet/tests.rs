//! The lists only shrink: a new finding fails them, a grown one too, and an entry that no longer applies is reported and lowered.

use std::collections::BTreeMap;

use super::{Check, Finding, Row, judge, list_text, render, shrink};
use crate::test_support::Tree;

const LIST: &str = "xtask/src/layout/exceptions/objects.tsv";

fn found(path: &str, count: usize) -> Finding {
    Finding { check: Check::Objects, path: path.to_owned(), count, what: "what".to_owned() }
}

fn listed(name: &str, list: &str) -> Tree {
    Tree::new(name, &[(LIST, list)])
}

fn read(tree: &Tree) -> String {
    std::fs::read_to_string(tree.root().join(LIST)).unwrap()
}

#[test]
fn a_finding_that_no_list_holds_is_new_and_one_within_its_entry_is_not() {
    let tree = listed("new", "# header\ncrates/a/src/a.rs\t3\ta table\n");
    let verdict = judge(tree.root(), &[Check::Objects], &[found("crates/a/src/a.rs", 3), found("crates/a/src/b.rs", 2)]).unwrap();
    assert_eq!(verdict.rows.get(&Check::Objects), Some(&Row { paths: 2, found: 5, listed: 1, new: 1, stale: 0 }));
    let new = verdict.new.first().unwrap();
    assert_eq!((new.path.as_str(), new.found, new.listed), ("crates/a/src/b.rs", 2, None));
}

#[test]
fn findings_at_one_path_add_up_against_its_entry() {
    let tree = listed("grown", "crates/a/src/a.rs\t3\ta table\n");
    let two = [found("crates/a/src/a.rs", 2), found("crates/a/src/a.rs", 2)];
    let verdict = judge(tree.root(), &[Check::Objects], &two).unwrap();
    let new = verdict.new.first().unwrap();
    assert_eq!((new.found, new.listed, new.what.as_str()), (4, Some(3), "what; what"));
}

#[test]
fn an_entry_that_is_more_than_what_is_found_is_stale() {
    let tree = listed("stale", "crates/a/src/a.rs\t5\ta table\ncrates/a/src/gone.rs\t2\ta table\n");
    let verdict = judge(tree.root(), &[Check::Objects], &[found("crates/a/src/a.rs", 3)]).unwrap();
    assert!(verdict.new.is_empty());
    let stale: Vec<_> = verdict.stale.iter().map(|s| (s.path.as_str(), s.listed, s.found)).collect();
    assert_eq!(stale, [("crates/a/src/a.rs", 5, 3), ("crates/a/src/gone.rs", 2, 0)]);
}

#[test]
fn shrinking_lowers_and_drops_but_never_adds_or_raises() {
    let tree = listed("shrink", "crates/a/src/a.rs\t5\ta table\ncrates/a/src/b.rs\t2\tone operation\ncrates/a/src/gone.rs\t2\ta table\n");
    let now = [found("crates/a/src/a.rs", 3), found("crates/a/src/b.rs", 9), found("crates/a/src/new.rs", 4)];
    assert_eq!(shrink(tree.root(), &[Check::Objects], &now).unwrap(), [LIST]);
    let text = read(&tree);
    let entries: Vec<&str> = text.lines().filter(|l| !l.starts_with('#')).collect();
    assert_eq!(entries, ["crates/a/src/a.rs\t3\ta table", "crates/a/src/b.rs\t2\tone operation"]);
    assert_eq!(shrink(tree.root(), &[Check::Objects], &now).unwrap(), Vec::<String>::new(), "nothing more to shrink");
}

#[test]
fn a_list_that_is_not_there_is_written_from_what_is_found() {
    let tree = Tree::new("create", &[]);
    let now = [found("crates/a/src/b.rs", 2), found("crates/a/src/a.rs", 3)];
    assert_eq!(shrink(tree.root(), &[Check::Objects], &now).unwrap(), [LIST]);
    let text = read(&tree);
    assert!(text.starts_with("# The findings of `cargo xtask layout` (check `objects`)"), "{text}");
    assert!(text.ends_with("crates/a/src/a.rs\t3\ncrates/a/src/b.rs\t2\n"), "{text}");
    assert_eq!(judge(tree.root(), &[Check::Objects], &now).unwrap().new, []);
}

#[test]
fn a_list_that_cannot_be_read_as_one_is_an_error() {
    for (name, list, why) in [
        ("bad", "crates/a/src/a.rs\n", "line 1: not a path, a tab and a number"),
        ("number", "# x\ncrates/a/src/a.rs\tmany\n", "line 2: not a path"),
        ("twice", "a\t1\tr\na\t2\tr\n", "line 2: a is listed twice"),
    ] {
        let error = judge(listed(name, list).root(), &[Check::Objects], &[]).unwrap_err();
        assert!(error.contains(why), "{error}");
    }
}

#[test]
fn the_report_holds_the_totals_by_check_and_crate_and_names_what_is_new_and_stale() {
    let tree = listed("render", "crates/b/src/gone.rs\t2\tnothing now\n");
    let findings = [found("crates/a/src/a.rs", 2), found("unit-tests/crates/a/x.rs", 1)];
    let verdict = judge(tree.root(), &[Check::Objects], &findings).unwrap();
    let text = render(&verdict, &findings);
    assert!(text.contains("objects              2         3        1      2      1"), "{text}");
    assert!(text.contains("crates/a                              2"), "{text}");
    assert!(text.contains("not in the lists (2):\n  objects crates/a/src/a.rs: what\n"), "{text}");
    assert!(text.contains("objects crates/b/src/gone.rs: listed 2, found 0"), "{text}");
}

#[test]
fn a_size_check_counts_paths_not_the_sizes() {
    let tree = Tree::new("sizes", &[]);
    let findings = [Finding { check: Check::LogicSize, path: "crates/a/src/a.rs".to_owned(), count: 900, what: "long".to_owned() }];
    let verdict = judge(tree.root(), &[Check::LogicSize], &findings).unwrap();
    assert!(render(&verdict, &findings).contains("size-logic           1         -        0      1      0"));
}

#[test]
fn an_entry_of_zero_with_nothing_found_is_stale_too() {
    let tree = listed("zero", "crates/a/src/gone.rs\t0\tnothing now\n");
    let verdict = judge(tree.root(), &[Check::Objects], &[]).unwrap();
    assert_eq!(verdict.stale.iter().map(|s| (s.listed, s.found)).collect::<Vec<_>>(), [(0, 0)]);
}

#[test]
fn shrinking_keeps_the_reason_of_a_row_it_lowers_and_writes_none_it_was_not_given() {
    let tree = listed("keep", "crates/a/src/a.rs\t5\tone table of the arguments\ncrates/a/src/b.rs\t4\n");
    let now = [found("crates/a/src/a.rs", 3), found("crates/a/src/b.rs", 2)];
    assert_eq!(shrink(tree.root(), &[Check::Objects], &now).unwrap(), [LIST]);
    let text = read(&tree);
    assert!(text.ends_with("crates/a/src/a.rs\t3\tone table of the arguments\ncrates/a/src/b.rs\t2\n"), "{text}");
    assert!(text.contains("a tab and the reason"), "the header says what the third column is: {text}");
}

#[test]
fn a_reason_with_a_tab_is_refused() {
    let error = judge(listed("tab", "crates/a/src/a.rs\t3\tone table\tof rows\n").root(), &[Check::Objects], &[]).unwrap_err();
    assert!(error.contains("line 1: the reason holds a tab"), "{error}");
    let error = shrink(listed("tab-shrink", "# x\ncrates/a/src/a.rs\t3\ta\tb\n").root(), &[Check::Objects], &[]).unwrap_err();
    assert!(error.contains("line 2: the reason holds a tab"), "{error}");
}

#[test]
fn the_report_prints_the_reason_beside_each_finding_a_row_holds() {
    let tree = listed("held", "crates/a/src/a.rs\t3\tone table of the rows\ncrates/b/src/gone.rs\t2\tnothing now\n");
    let findings = [found("crates/a/src/a.rs", 2)];
    let text = render(&judge(tree.root(), &[Check::Objects], &findings).unwrap(), &findings);
    assert!(
        text.contains("held by the lists, with their reasons (1):\n  objects crates/a/src/a.rs: found 2, listed 3: one table of the rows\n"),
        "{text}"
    );
    assert!(!text.contains("with no reason"), "{text}");
    let text = render(&judge(listed("grown", "crates/a/src/a.rs\t1\tone table\n").root(), &[Check::Objects], &findings).unwrap(), &findings);
    assert!(!text.contains("held by the lists"), "a finding past its row is not held: {text}");
}

#[test]
fn the_report_names_the_rows_that_have_no_reason() {
    for (name, list) in [("two", "crates/a/src/a.rs\t3\n"), ("empty", "crates/a/src/a.rs\t3\t\n"), ("blank", "crates/a/src/a.rs\t3\t  \n")] {
        let findings = [found("crates/a/src/a.rs", 3)];
        let text = render(&judge(listed(name, list).root(), &[Check::Objects], &findings).unwrap(), &findings);
        assert!(text.contains("entries of the lists with no reason (1):\n  objects crates/a/src/a.rs\n"), "{name}: {text}");
        assert!(text.contains("found 3, listed 3: no reason"), "{name}: {text}");
    }
}

/// A list that a shrink writes again must start as it does now, or the shrink rewrites the comment lines of every list it touches.
#[test]
fn every_list_of_the_repository_starts_with_the_comment_lines_a_shrink_writes() {
    let root = crate::root();
    for check in Check::LAYOUT.into_iter().chain(Check::SIZES) {
        let text = std::fs::read_to_string(root.join(check.list())).unwrap();
        assert!(text.starts_with(&list_text(check, &BTreeMap::new())), "{}: its comment lines are not the ones `--shrink` writes", check.list());
    }
}
