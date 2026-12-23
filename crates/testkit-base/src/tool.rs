//! The programs of the machine that a test runs beside its own code, such as poppler's, fish, zip or curl. A test that needs one and does not find it is
//! skipped on a developer's machine, and fails where `CI` is set, so that the hosted gate cannot pass without holding what the test holds
//! (`docs/testing.md`, "Programs that tests run").

use std::process::{Command, Stdio};

/// Whether `tool` starts on this machine. See [`found_or_skip`] for what happens when it does not.
pub fn is_here(tool: &str) -> bool {
    found_or_skip(tool, starts(tool))
}

/// Whether the machine can run `tool` at all: what it answers is not read, for not every program knows `--version`.
fn starts(tool: &str) -> bool {
    Command::new(tool).arg("--version").stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status().is_ok()
}

/// `found`, which says whether `tool` may be used here. When it may not, the test says `SKIPPED` and is to return; where `CI` is set it fails instead.
pub fn found_or_skip(tool: &str, found: bool) -> bool {
    judge(tool, found, std::env::var_os("CI").is_some())
}

fn judge(tool: &str, found: bool, in_ci: bool) -> bool {
    if !found {
        assert!(!in_ci, "{tool} is not on this machine and CI is set: install it in the jobs of .github/workflows/ci.yml that run the tests");
        eprintln!("SKIPPED: {tool} is not on this machine");
    }
    found
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/testkit-base/src/tool/tests.rs"]
mod tests;
