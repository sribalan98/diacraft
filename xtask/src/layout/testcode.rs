//! The check for test and proof code in logic files, other than the declarations of the test and proof modules.

use crate::layout::gate::Gate;
use crate::layout::marks::{self, Gated};
use crate::layout::ratchet::{Check, Finding};
use crate::layout::repo::{Kind, Repo};

/// The test and proof code of the logic files.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct TestCode {
    pub(crate) findings: Vec<Finding>,
    /// The inline test modules, the files that hold one and their lines.
    pub(crate) inline_tests: usize,
    pub(crate) inline_test_files: usize,
    pub(crate) inline_test_lines: usize,
    /// The inline Kani modules and their lines.
    pub(crate) inline_kani: usize,
    pub(crate) inline_kani_lines: usize,
    /// The items outside an inline module that only a test or proof build keeps.
    pub(crate) items: usize,
}

/// Reads each logic file for test and proof code. A file that cannot be read is a finding.
pub(crate) fn check(repo: &Repo) -> TestCode {
    let mut found = TestCode::default();
    for (path, source) in repo.sources.iter().filter(|(_, s)| s.kind == Kind::Logic) {
        if !["cfg", "#[test", "kani"].iter().any(|word| source.text.contains(word)) {
            continue;
        }
        let marks = match marks::of(&source.text) {
            Ok(marks) => marks,
            Err(why) => {
                found.findings.push(Finding { check: Check::TestCode, path: path.clone(), count: 1, what: why });
                continue;
            }
        };
        let mut what = Vec::new();
        let mut has_inline_test = false;
        for mark in &marks.marks {
            match (&mark.what, mark.gate) {
                (Gated::Declaration, _) => continue,
                (Gated::Module { name, lines }, Gate::Test) => {
                    has_inline_test = true;
                    found.inline_tests += 1;
                    found.inline_test_lines += lines;
                    what.push(format!("an inline test module `{name}` (line {})", mark.line));
                }
                (Gated::Module { name, lines }, Gate::Kani) => {
                    found.inline_kani += 1;
                    found.inline_kani_lines += lines;
                    what.push(format!("an inline Kani module `{name}` (line {})", mark.line));
                }
                (Gated::Item, gate) => {
                    found.items += 1;
                    let build = if gate == Gate::Test { "test" } else { "Kani" };
                    what.push(format!("an item of a {build} build alone (line {})", mark.line));
                }
            }
        }
        found.inline_test_files += usize::from(has_inline_test);
        if !what.is_empty() {
            found.findings.push(Finding { check: Check::TestCode, path: path.clone(), count: what.len(), what: what.join(", ") });
        }
    }
    found
}

#[cfg(test)]
#[path = "../../../unit-tests/xtask/src/layout/testcode/tests.rs"]
mod tests;
