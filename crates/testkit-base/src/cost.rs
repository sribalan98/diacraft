//! Memory and child-process probes for tests: what this process holds, and a test run in a process of its own under an address-space limit.

use std::process::Command;

/// The first number on the line `key` of `/proc/self/status` (kibibytes on the memory lines). `None` when the file cannot be read or has no
/// such line with a number (only Linux has the file). Each caller says for itself what a missing line means.
pub fn status_kib(key: &str) -> Option<u64> {
    let text = std::fs::read_to_string("/proc/self/status").ok()?;
    text.lines()
        .find_map(|l| l.strip_prefix(key))
        .and_then(|rest| rest.trim_start_matches(':').split_whitespace().next().and_then(|n| n.parse().ok()))
}

/// The peak resident memory of this process so far, in bytes; 0 where it cannot be read.
pub fn peak_rss_bytes() -> u64 {
    status_kib("VmHWM:").map_or(0, |kib| kib.saturating_mul(1024))
}

/// Runs the ignored test `child_test` of this test binary in a process of its own, under `ulimit -v limit_kib`, with `scenario` in the variable
/// `env_key`: whether it ended well, and what it printed. A child that ends badly has its output printed. A child that ends well and ran no test,
/// because the name fits none, fails the caller: it would otherwise pass its test with nothing measured.
#[expect(clippy::expect_used, reason = "a child that cannot be started fails its test, as an assertion does")]
pub fn run_child(child_test: &str, env_key: &str, scenario: &str, limit_kib: u64) -> (bool, String) {
    let exe = std::env::current_exe().expect("the path of this test binary");
    let script = format!("ulimit -v {limit_kib} && exec \"$0\" --exact {child_test} --ignored --nocapture --test-threads=1");
    let out = Command::new("/bin/sh").arg("-c").arg(script).arg(exe).env(env_key, scenario).output().expect("run /bin/sh");
    let (stdout, stderr) = (String::from_utf8_lossy(&out.stdout).into_owned(), String::from_utf8_lossy(&out.stderr).into_owned());
    if !out.status.success() {
        eprintln!("child `{scenario}` under {limit_kib} KiB ended with {:?}\nstdout:\n{stdout}\nstderr:\n{stderr}", out.status);
    }
    assert!(!out.status.success() || stdout.contains("1 passed"), "the child ran no test: nothing is named `{child_test}` in this binary\n{stdout}");
    (out.status.success(), stdout)
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/testkit-base/src/cost/tests.rs"]
mod tests;
