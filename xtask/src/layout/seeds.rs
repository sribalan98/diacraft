//! The check for proptest: each seed file belongs to a test file, and each `proptest!` block of a unit test names its seed file beside the
//! test file, since proptest's own way finds no seed for a test file outside the crate.

use crate::code::i18n::source::{Token, tokens};
use crate::layout::ratchet::{Check, Finding};
use crate::layout::repo::{Kind, Repo, crate_of, tree_of};

/// The folder and the files of the seeds proptest keeps beside a crate's root.
const FOLDER: &str = "proptest-regressions";

/// The persistence a unit test's block names.
const WITH_SOURCE: &str = "proptest-regressions";

/// The test file that the seed file `path` keeps seeds for, `None` when `path` is no seed file.
fn test_file_of(path: &str) -> Option<String> {
    if let Some(stem) = path.strip_suffix(".proptest-regressions") {
        return Some(format!("{stem}.rs"));
    }
    let (before, after) = path.split_once(&format!("{FOLDER}/"))?;
    let below = after.strip_suffix(".txt")?;
    let folder = before.strip_suffix('/')?;
    Some(match (tree_of(folder), folder.strip_suffix("/tests")) {
        (Some("integration-tests/"), _) => format!("{folder}/it/{below}.rs"),
        (_, Some(crate_folder)) => format!("{crate_folder}/tests/it/{below}.rs"),
        _ => format!("{folder}/src/{below}.rs"),
    })
}

/// How many `proptest!` blocks of `text` name no seed file beside the test file.
fn without_persistence(text: &str) -> usize {
    let (tokens, _) = tokens(text);
    let mut without = 0;
    for (at, _) in tokens.iter().enumerate().filter(|(_, t)| **t == Token::Ident("proptest".to_owned())) {
        if tokens.get(at + 1) != Some(&Token::Punct('!')) {
            continue;
        }
        let mut depth = 0usize;
        let mut block = Vec::new();
        for token in tokens.iter().skip(at + 2) {
            match token {
                Token::Punct('(' | '[' | '{') => depth += 1,
                Token::Punct(')' | ']' | '}') => depth = depth.saturating_sub(1),
                _ => {}
            }
            block.push(token);
            if depth == 0 {
                break;
            }
        }
        let named = block.windows(3).any(
            |w| matches!(w, [Token::Ident(source), Token::Punct('('), Token::Text { text, .. }] if source == "WithSource" && text == WITH_SOURCE),
        );
        without += usize::from(!named);
    }
    without
}

/// Whether the source at `path` may hold unit tests: not an integration test, nor a harness.
fn holds_unit_tests(path: &str, kind: Kind) -> bool {
    let integration =
        tree_of(path) == Some("integration-tests/") || crate_of(path).is_some_and(|c| path.get(c.len()..).is_some_and(|r| r.starts_with("/tests/")));
    matches!(kind, Kind::Logic | Kind::Test) && !integration
}

pub(crate) fn check(repo: &Repo) -> Vec<Finding> {
    let mut findings = Vec::new();
    for path in &repo.files {
        if let Some(test) = test_file_of(path)
            && !repo.sources.contains_key(&test)
        {
            let what = format!("keeps seeds for {test}, which is not there");
            findings.push(Finding { check: Check::Seeds, path: path.clone(), count: 1, what });
        }
    }
    for (path, source) in &repo.sources {
        if !holds_unit_tests(path, source.kind) || !source.text.contains("proptest!") {
            continue;
        }
        let count = without_persistence(&source.text);
        if count > 0 {
            let what = format!(
                "{count} `proptest!` block(s) without `failure_persistence: Some(Box::new(FileFailurePersistence::WithSource(\"{WITH_SOURCE}\")))`"
            );
            findings.push(Finding { check: Check::Seeds, path: path.clone(), count, what });
        }
    }
    findings
}

#[cfg(test)]
#[path = "../../../unit-tests/xtask/src/layout/seeds/tests.rs"]
mod tests;
