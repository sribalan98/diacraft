//! The `cargo xtask ci` runner: steps in order, stopping at the first failure, and a summary block.

use std::cell::RefCell;
use std::process::Command;

use xtask::ci::{Outcome, Step, run_steps, summary};

fn ok() -> Result<Outcome, String> {
    Ok(Outcome::Ok)
}

/// The names `cargo xtask ci --list` prints. `CARGO` names no program, so a step that ran a `cargo` command would fail.
fn listed_steps() -> Vec<String> {
    let out = Command::new(env!("CARGO_BIN_EXE_xtask")).args(["ci", "--list"]).env("CARGO", "no-such-cargo").output().unwrap();
    let errors = String::from_utf8_lossy(&out.stderr);
    assert!(out.status.success() && errors.is_empty(), "`xtask ci --list` failed or ran a step: {errors}");
    String::from_utf8(out.stdout).unwrap().lines().map(str::to_owned).collect()
}

/// The first column of the table of the gate's steps in `docs/development.md`, under "The gate".
fn documented_steps() -> Vec<String> {
    let page = std::fs::read_to_string(xtask::root().join("docs/development.md")).unwrap();
    let section = page.lines().skip_while(|line| *line != "## The gate").skip(1).take_while(|line| !line.starts_with("## "));
    let rows = section.filter_map(|line| line.strip_prefix("| ")?.split_once(" |"));
    rows.map(|(name, _)| name.to_owned()).filter(|name| name != "Step").collect()
}

/// The steps of the gate are the rows of that table, in its order.
#[test]
fn ci_list_names_the_steps_the_development_page_lists_in_order() {
    let listed = listed_steps();
    assert!(listed.len() >= 20, "only {} steps: {listed:?}", listed.len());
    assert_eq!(listed, documented_steps());
}

/// The lists of `layout` and `sizes` are held by the gate, right after the formatting.
#[test]
fn the_gate_checks_the_layout_and_the_sizes_after_fmt() {
    let listed = listed_steps();
    assert_eq!(listed.iter().take(3).collect::<Vec<_>>(), ["fmt", "layout --deny", "sizes --deny"], "{listed:?}");
}

#[test]
fn every_step_is_listed_as_ok_or_skip() {
    let steps: Vec<Step> =
        vec![("fmt", Box::new(ok)), ("deny", Box::new(|| Ok(Outcome::Skipped("cargo-deny is not installed".into())))), ("layers", Box::new(ok))];
    let (text, result) = run_steps(&steps);
    assert!(result.is_ok());
    assert_eq!(
        text,
        "\nCI summary:\n  ok    fmt\n  skip  deny (cargo-deny is not installed)\n  ok    layers\n\nCI passed: 3 steps, 2 ok, 1 skipped\n"
    );
}

#[test]
fn the_first_failure_stops_the_run() {
    let ran = RefCell::new(Vec::new());
    let (text, result) = {
        let steps: Vec<Step<'_>> = vec![
            (
                "fmt",
                Box::new(|| {
                    ran.borrow_mut().push("fmt");
                    ok()
                }),
            ),
            (
                "clippy",
                Box::new(|| {
                    ran.borrow_mut().push("clippy");
                    Err("2 warnings".into())
                }),
            ),
            (
                "test",
                Box::new(|| {
                    ran.borrow_mut().push("test");
                    ok()
                }),
            ),
            (
                "wasm",
                Box::new(|| {
                    ran.borrow_mut().push("wasm");
                    ok()
                }),
            ),
        ];
        run_steps(&steps)
    };
    assert_eq!(*ran.borrow(), ["fmt", "clippy"], "steps after the failure must not run");
    assert_eq!(result.unwrap_err(), "ci failed at `clippy`");
    assert_eq!(text, "\nCI summary:\n  ok    fmt\n  FAIL  clippy: 2 warnings\n  -     test (not run)\n  -     wasm (not run)\n");
}

#[test]
fn a_failure_after_a_skip_keeps_the_skip_in_the_summary() {
    let steps: Vec<Step> = vec![("a", Box::new(|| Ok(Outcome::Skipped("nothing to check".into())))), ("b", Box::new(|| Err("x".into())))];
    let (text, result) = run_steps(&steps);
    assert!(result.is_err());
    assert_eq!(text, "\nCI summary:\n  skip  a (nothing to check)\n  FAIL  b: x\n");
}

#[test]
fn the_summary_renders_without_running_anything() {
    assert_eq!(summary(&[], None, &[]), "\nCI summary:\n");
    let done = [("a", Outcome::Ok)];
    assert_eq!(summary(&done, Some(("b", "bad")), &["c"]), "\nCI summary:\n  ok    a\n  FAIL  b: bad\n  -     c (not run)\n");
}

#[test]
fn an_unknown_argument_to_ci_is_refused_without_running_the_gate() {
    for args in [&["ci", "--lsit"][..], &["ci", "--list", "extra"]] {
        let out = Command::new(env!("CARGO_BIN_EXE_xtask")).args(args).env("CARGO", "no-such-cargo").output().unwrap();
        assert_eq!(out.status.code(), Some(1), "{args:?}: {:?}", out.status);
        assert_eq!(String::from_utf8_lossy(&out.stderr), "error: usage: cargo xtask ci [--list]\n", "{args:?}");
        assert!(out.stdout.is_empty(), "{args:?}: {}", String::from_utf8_lossy(&out.stdout));
    }
}
