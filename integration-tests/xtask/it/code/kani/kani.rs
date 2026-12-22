//! `cargo xtask kani` and its step of `ci`: the Kani proofs. The gate compiles every harness (`kani check`, skipped without Kani 0.68.0) and the
//! command proves them; neither needs Kani here, so the tests read what Kani prints from text and run the decisions on their own.

use std::cell::RefCell;
use std::ffi::OsStr;
use std::path::PathBuf;

use xtask::ci::Outcome;
use xtask::code::kani::{
    DEFAULT_JOBS, HARNESS_TIMEOUT, MIN_CRATES, PAGE, Proof, Proved, Report, RunResult, Step, VERSION, alone_command, check_page, check_table,
    check_with, codegen_command, gate, installed_version, judge, list_command, machine_unavailable, parse_jobs, prove_command, prove_crate,
    prove_crates, prove_with, read_list, read_report, setup_dir, summary, unavailable, write_page, write_table,
};

// --- Kani's set-up, which the version probe would otherwise run ---

/// What `cargo kani --version` prints on a machine where Kani is set up.
const PRINTED: &str = "Kani Rust Verifier 0.68.0 (cargo plugin)\nCBMC 6.11.0\n";

// --- what Kani prints ---

const GOOD: &str = "\
Thread 1: Checking harness kani_proofs::alpha...
Thread 0: Checking harness kani_proofs::beta...
Thread 1:
VERIFICATION RESULT:
 ** 0 of 7 failed

 ** 3 of 3 cover properties satisfied

VERIFICATION:- SUCCESSFUL
Verification Time: 0.5s
Thread 0:
VERIFICATION RESULT:
 ** 0 of 36 failed

VERIFICATION:- SUCCESSFUL
Verification Time: 63.0s
Manual Harness Summary:
Complete - 2 successfully verified harnesses, 0 failures, 2 total.
";

const FAILED: &str = "\
Thread 0: Checking harness kani_proofs::alpha...
Thread 1: Checking harness kani_proofs::beta...
Thread 0:
VERIFICATION RESULT:
 ** 1 of 9 failed
Failed Checks: assertion failed: x < 1
 File: \"kani-tests/crates/calc/src/lib/kani_proofs.rs\", line 7, in kani_proofs::alpha

VERIFICATION:- FAILED
Verification Time: 0.1s
Thread 1:
VERIFICATION RESULT:
 ** 0 of 4 failed
VERIFICATION:- SUCCESSFUL
Verification Time: 0.1s
Manual Harness Summary:
Verification failed for - kani_proofs::alpha
Complete - 1 successfully verified harnesses, 1 failures, 2 total.
";

const TIMED_OUT: &str = "\
Thread 2: Checking harness kani_proofs::slow...
Thread 3: Checking harness kani_proofs::quick...
Thread 3:
VERIFICATION RESULT:
 ** 0 of 1 failed
VERIFICATION:- SUCCESSFUL
Verification Time: 0.1s
Thread 2:
CBMC failed
VERIFICATION:- FAILED
CBMC timed out. You may want to rerun your proof with a larger timeout or use stubbing to reduce the size of the code the verifier reasons about.
Manual Harness Summary:
Verification failed for - kani_proofs::slow
Complete - 1 successfully verified harnesses, 1 failures, 2 total.
";

const UNREACHED: &str = "\
Thread 0: Checking harness kani_proofs::vacuous...
Thread 1: Checking harness kani_proofs::fine...
Thread 1:
VERIFICATION RESULT:
 ** 0 of 4 failed
 ** 2 of 2 cover properties satisfied
VERIFICATION:- SUCCESSFUL
Thread 0:
VERIFICATION RESULT:
 ** 0 of 4 failed
 ** 1 of 3 cover properties satisfied (2 unreachable)
VERIFICATION:- SUCCESSFUL
Complete - 2 successfully verified harnesses, 0 failures, 2 total.
";

const FAILED_WITH_COVERS: &str = "\
Thread 0: Checking harness kani_proofs::alpha...
Thread 1: Checking harness kani_proofs::beta...
Thread 0:
VERIFICATION RESULT:
 ** 1 of 9 failed
 ** 1 of 3 cover properties satisfied (2 unreachable)
Failed Checks: assertion failed: x < 1
VERIFICATION:- FAILED
Thread 1:
VERIFICATION RESULT:
 ** 0 of 4 failed
 ** 1 of 2 cover properties satisfied
VERIFICATION:- SUCCESSFUL
Manual Harness Summary:
Verification failed for - kani_proofs::alpha
Complete - 1 successfully verified harnesses, 1 failures, 2 total.
";

/// Two harnesses proved, each with its block, and Kani's closing line.
const PROVED: &str = GOOD;

// --- a crate whose run lost results ---

const ALPHA: &str = "kani_proofs::alpha";
const BETA: &str = "kani_proofs::beta";
const GAMMA: &str = "kani_proofs::gamma";
const DELTA: &str = "kani_proofs::delta";

const TABLE: &str = "| Crate | Harnesses |\n| --- | ---: |\n| crates/a | 2 |\n| crates/b | 1 |\n| **Total** | **3** |";

// --- Kani's version ---

#[test]
fn the_version_is_the_one_the_proofs_are_written_for() {
    assert_eq!(VERSION, "0.68.0", "the install line in docs/proofs.md says the same");
}

#[test]
fn the_installed_version_is_read_from_the_first_line_of_cargo_kani_version() {
    assert_eq!(installed_version("Kani Rust Verifier 0.68.0 (cargo plugin)\nCBMC 6.11.0\n"), Some("0.68.0"));
    assert_eq!(installed_version("CBMC 6.11.0\nKani Rust Verifier 0.69.1 (cargo plugin)\n"), Some("0.69.1"));
    assert_eq!(installed_version("error: no such command: `kani`\n"), None);
    assert_eq!(installed_version(""), None);
}

#[test]
fn kani_cannot_be_used_when_it_is_missing_or_not_the_pinned_version() {
    assert_eq!(unavailable(Some("Kani Rust Verifier 0.68.0 (cargo plugin)\n")), None);
    let missing = unavailable(None).unwrap();
    assert!(
        missing.contains("not installed") && missing.contains("kani-verifier --version 0.68.0") && missing.contains("cargo kani setup"),
        "{missing}"
    );
    let unreadable = unavailable(Some("something else\n")).unwrap();
    assert!(unreadable.contains("not installed"), "{unreadable}");
    let other = unavailable(Some("Kani Rust Verifier 0.67.0 (cargo plugin)\n")).unwrap();
    assert!(other.contains("0.67.0") && other.contains("0.68.0"), "{other}");
    assert!(unavailable(Some("Kani Rust Verifier 0.68.01 (cargo plugin)\n")).is_some(), "a version that merely starts with the pin is another");
}

#[test]
fn kanis_files_are_in_kani_home_when_it_is_set_and_else_in_the_dot_kani_of_the_home() {
    assert_eq!(setup_dir(Some("/opt/k"), Some("/home/u")), Some(PathBuf::from("/opt/k/kani-0.68.0")));
    assert_eq!(setup_dir(Some("/opt/k"), None), Some(PathBuf::from("/opt/k/kani-0.68.0")));
    assert_eq!(setup_dir(None, Some("/home/u")), Some(PathBuf::from("/home/u/.kani/kani-0.68.0")));
    assert_eq!(setup_dir(None, None), None, "no place to look");
    // Kani reads `KANI_HOME` as set when it is empty (`env::var`), so the folder is then relative to where it runs: the same here.
    assert_eq!(setup_dir(Some(""), Some("/home/u")), Some(PathBuf::from("kani-0.68.0")));
    assert!(setup_dir(None, Some("/home/u")).is_some_and(|d| d.ends_with(format!("kani-{VERSION}"))), "the folder is named for the pinned release");
}

/// `cargo kani --version` runs the first-time setup, a download of 485 MB, when the release's folder is missing: the gate must not ask.
#[test]
fn a_machine_where_kani_was_never_set_up_is_skipped_and_is_not_asked_its_version() {
    let home = crate::TempDir::new("kani-home");
    let kani_home = home.path().to_str().unwrap();
    let probed = RefCell::new(0);
    let probe = || {
        *probed.borrow_mut() += 1;
        Some(PRINTED.to_string())
    };
    let why = machine_unavailable(Some(kani_home), None, probe).unwrap();
    assert!(why.contains("not set up") && why.contains("kani-0.68.0") && why.contains("cargo kani setup"), "{why}");
    assert!(why.contains(kani_home), "the reason names the folder it looked in: {why}");
    // The same with the default place, an empty home.
    let why = machine_unavailable(None, Some(kani_home), probe).unwrap();
    assert!(why.contains("not set up") && why.contains(".kani"), "{why}");
    // And with nowhere to look.
    let why = machine_unavailable(None, None, probe).unwrap();
    assert!(why.contains("KANI_HOME") && why.contains("HOME"), "{why}");
    assert_eq!(*probed.borrow(), 0, "the probe ran");
}

#[test]
fn a_machine_that_was_set_up_is_asked_its_version() {
    let home = crate::TempDir::new("kani-home-set-up");
    home.write("kani-0.68.0/rust-toolchain-version", "nightly\n");
    let kani_home = home.path().to_str().unwrap();
    assert_eq!(machine_unavailable(Some(kani_home), None, || Some(PRINTED.to_string())), None);
    assert!(machine_unavailable(Some(kani_home), None, || None).unwrap().contains("not installed"));
    let other = machine_unavailable(Some(kani_home), None, || Some("Kani Rust Verifier 0.67.0 (cargo plugin)\n".to_string())).unwrap();
    assert!(other.contains("0.67.0") && other.contains("0.68.0"), "{other}");
    // The default place: `.kani` in the home.
    let user = crate::TempDir::new("kani-user-home");
    user.write(".kani/kani-0.68.0/rust-toolchain-version", "nightly\n");
    assert_eq!(machine_unavailable(None, Some(user.path().to_str().unwrap()), || Some(PRINTED.to_string())), None);
    // A folder for another release is not this one's.
    let old = crate::TempDir::new("kani-old-release");
    old.write("kani-0.67.0/rust-toolchain-version", "nightly\n");
    assert!(machine_unavailable(Some(old.path().to_str().unwrap()), None, || panic!("not set up for 0.68.0: no probe")).is_some());
}

// --- the step of ci ---

/// The step skips, with the reason, when Kani cannot be used, and never runs the compile; it is not a failure.
#[test]
fn the_step_skips_without_kani_and_does_not_compile_anything() {
    for output in [None, Some("Kani Rust Verifier 0.67.0 (cargo plugin)\n"), Some("junk\n")] {
        match gate(unavailable(output), || panic!("the compile must not run without Kani 0.68.0")) {
            Ok(Outcome::Skipped(why)) => assert!(why.contains("0.68.0"), "{why}"),
            other => panic!("expected a skip, got {other:?}"),
        }
    }
}

#[test]
fn the_step_runs_the_compile_with_kani_and_passes_on_what_it_says() {
    assert_eq!(gate(None, || Ok(Outcome::Ok)), Ok(Outcome::Ok));
    assert_eq!(gate(None, || Err("crates/x: does not compile".into())), Err("crates/x: does not compile".to_string()));
    assert_eq!(gate(None, || Ok(Outcome::Skipped("no crate has a Kani harness".into()))), Ok(Outcome::Skipped("no crate has a Kani harness".into())));
}

// --- the commands ---

fn args_of(cmd: &std::process::Command) -> Vec<String> {
    cmd.get_args().map(OsStr::to_string_lossy).map(|a| a.into_owned()).collect()
}

#[test]
fn the_proof_run_is_parallel_terse_and_limited_in_time_per_harness() {
    let args = args_of(&prove_command("crates/calc", 4));
    let expected = [
        "kani",
        "--manifest-path",
        "crates/calc/Cargo.toml",
        "-j",
        "4",
        "--output-format=terse",
        "-Z",
        "unstable-options",
        "--harness-timeout",
        HARNESS_TIMEOUT,
    ];
    assert_eq!(args, expected);
    assert!(HARNESS_TIMEOUT.ends_with('s') && HARNESS_TIMEOUT.trim_end_matches('s').parse::<u32>().is_ok(), "seconds, as Kani reads it");
}

/// `--manifest-path` and not `-p`: from the workspace root `-p` ignores a crate's `[package.metadata.kani.flags]` (the calc crate turns Kani's
/// NaN check off there), and a proof then fails at an `inf - inf` that the code answers with `#NUM!`.
#[test]
fn the_runs_point_at_the_crates_manifest_and_do_not_use_dash_p() {
    for args in [args_of(&prove_command("crates/units", 2)), args_of(&codegen_command("crates/units"))] {
        assert!(args.windows(2).any(|w| w == ["--manifest-path", "crates/units/Cargo.toml"]), "{args:?}");
        assert!(!args.iter().any(|a| a == "-p"), "{args:?}");
    }
}

#[test]
fn the_ci_step_only_compiles() {
    assert_eq!(
        args_of(&codegen_command("crates/calc")),
        ["kani", "--manifest-path", "crates/calc/Cargo.toml", "-Z", "unstable-options", "--only-codegen"]
    );
}

#[test]
fn the_default_is_four_jobs_and_the_option_overrides_it() {
    assert_eq!(DEFAULT_JOBS, 4, "the machine is shared: not every thread");
    assert_eq!(parse_jobs(&[]), Ok(4));
    assert_eq!(parse_jobs(&["-j", "16"]), Ok(16));
    assert_eq!(parse_jobs(&["--jobs", "1"]), Ok(1));
    for bad in [&["-j"][..], &["-j", "0"], &["-j", "many"], &["-j", "-3"], &["--harness", "x"], &["-j", "4", "5"]] {
        let err = parse_jobs(bad).unwrap_err();
        assert!(err.contains("usage: cargo xtask kani"), "{bad:?}: {err}");
    }
}

#[test]
fn a_run_that_proved_every_harness_passes_and_counts_them() {
    let names = || vec!["kani_proofs::alpha".to_string(), "kani_proofs::beta".to_string()];
    assert_eq!(read_report(GOOD), Report { verified: Some(2), total: Some(2), started: names(), finished: names(), ..Report::default() });
    assert_eq!(judge("crates/calc", true, GOOD), Ok(2));
}

#[test]
fn a_failed_harness_fails_the_run_and_is_named() {
    let report = read_report(FAILED);
    assert_eq!(report.failed, ["kani_proofs::alpha"]);
    assert_eq!((report.verified, report.total), (Some(1), Some(2)));
    let err = judge("crates/calc", false, FAILED).unwrap_err();
    assert!(err.starts_with("crates/calc: ") && err.contains("1 failed: kani_proofs::alpha"), "{err}");
    assert!(!err.contains("beta"), "a harness that passed is not named: {err}");
    // Even a run that exited 0 with a failure listed is a failure: the text is read, not only the status.
    assert!(judge("crates/calc", true, FAILED).is_err());
}

#[test]
fn a_harness_that_times_out_fails_the_run_and_is_named_as_a_timeout() {
    let report = read_report(TIMED_OUT);
    assert_eq!(report.timed_out, ["kani_proofs::slow"]);
    let err = judge("crates/geom", false, TIMED_OUT).unwrap_err();
    assert!(err.contains("1 timed out after 1500s: kani_proofs::slow"), "{err}");
    assert!(!err.contains("1 failed"), "a timeout is not also listed as a failure: {err}");
    assert!(!err.contains("quick"), "{err}");
}

/// Kani counts such a harness as verified: an assumption that left no input makes every assertion hold. The gate does not.
#[test]
fn a_cover_that_no_input_reaches_fails_the_run_and_names_the_harness() {
    assert_eq!(read_report(UNREACHED).unreached, ["kani_proofs::vacuous"]);
    let err = judge("crates/calc", true, UNREACHED).unwrap_err();
    assert!(err.contains("kani::cover!") && err.contains("kani_proofs::vacuous") && !err.contains("fine"), "{err}");
}

/// A harness that failed has stopped short of some of its covers, and says so; the run is not also told that its covers were unreached, as a
/// harness that timed out is not also listed as failed.
#[test]
fn a_harness_that_failed_is_not_also_listed_as_having_an_unreached_cover() {
    let report = read_report(FAILED_WITH_COVERS);
    assert_eq!(report.failed, ["kani_proofs::alpha"]);
    assert_eq!(report.unreached, ["kani_proofs::alpha", "kani_proofs::beta"], "the report says what Kani printed");
    let err = judge("crates/calc", false, FAILED_WITH_COVERS).unwrap_err();
    assert!(err.contains("1 failed: kani_proofs::alpha"), "{err}");
    assert!(err.contains("1 with a `kani::cover!` that no input reaches"), "{err}");
    assert!(err.ends_with("kani_proofs::beta"), "the harness that passed and has the unreached cover is the one named: {err}");
    assert_eq!(err.matches("kani_proofs::alpha").count(), 1, "a failed harness is named once: {err}");
    // With no other harness at fault, the failure alone is reported.
    let alone = FAILED_WITH_COVERS.replace(" ** 1 of 2 cover properties satisfied\n", " ** 2 of 2 cover properties satisfied\n");
    let err = judge("crates/calc", false, &alone).unwrap_err();
    assert!(err.contains("1 failed: kani_proofs::alpha") && !err.contains("kani::cover!"), "{err}");
}

#[test]
fn a_run_of_one_thread_is_read_too() {
    let text = "Checking harness kani_proofs::only...\nVERIFICATION RESULT:\n ** 0 of 3 failed\n ** 1 of 2 cover properties satisfied\n\nComplete - 1 successfully verified harnesses, 0 failures, 1 total.\n";
    assert_eq!(read_report(text).unreached, ["kani_proofs::only"]);
}

#[test]
fn a_crash_that_names_no_harness_and_a_run_that_proved_nothing_fail() {
    let err = judge("crates/calc", false, "error: could not compile `diacraft-calc`\n").unwrap_err();
    assert!(err.contains("named no harness"), "{err}");
    let none = judge("crates/calc", true, "No proof harnesses (functions with #[kani::proof]) were found to verify.\n").unwrap_err();
    assert!(none.contains("nothing was proved"), "{none}");
    let zero = judge("crates/calc", true, "Complete - 0 successfully verified harnesses, 0 failures, 0 total.\n").unwrap_err();
    assert!(zero.contains("nothing was proved"), "{zero}");
}

#[test]
fn every_problem_of_a_run_is_in_the_one_error() {
    let text = format!("{FAILED}{TIMED_OUT}{UNREACHED}");
    let err = judge("crates/calc", false, &text).unwrap_err();
    assert!(err.contains("kani_proofs::alpha") && err.contains("timed out") && err.contains("kani_proofs::vacuous"), "{err}");
}

// --- the runs, through a runner ---

/// A scratch repository with the crates `declared` (a harness file the crate's `lib.rs` declares) and `undeclared` (one it does not).
fn repo_with_harnesses(tag: &str, declared: &[&str], undeclared: &[&str]) -> crate::TempDir {
    let dir = crate::git_repo(tag);
    for name in declared {
        dir.write(&format!("crates/{name}/src/lib.rs"), "#[cfg(kani)]\nmod kani_proofs;\n");
        dir.write(&format!("crates/{name}/src/kani_proofs.rs"), "");
    }
    for name in undeclared {
        dir.write(&format!("crates/{name}/src/lib.rs"), "mod kani_proofs;\n");
        dir.write(&format!("crates/{name}/src/kani_proofs.rs"), "");
    }
    dir
}

/// Runs `prove_with` on `root` with a runner that answers by the crate's directory and notes each call.
fn prove_through(
    why_not: Option<String>,
    root: &std::path::Path,
    answer: impl Fn(&str) -> Result<(bool, String), String>,
) -> (Result<Outcome, String>, Vec<(String, usize)>) {
    let calls = RefCell::new(Vec::new());
    let result = prove_with(why_not, root, 3, &mut |dir, step| match step {
        Step::All(jobs) => {
            calls.borrow_mut().push((dir.to_string(), jobs));
            answer(dir)
        }
        other => Err(format!("unexpected step {other:?}")),
    });
    (result, calls.into_inner())
}

#[test]
fn the_proof_run_proves_each_crate_in_turn_with_the_jobs_it_was_given() {
    let repo = repo_with_harnesses("kani-prove-ok", &["b", "a"], &[]);
    let (result, calls) = prove_through(None, repo.path(), |_| Ok((true, PROVED.to_string())));
    assert_eq!(result, Ok(Outcome::Ok));
    assert_eq!(calls, [("crates/a".to_string(), 3), ("crates/b".to_string(), 3)], "every crate, sorted, with the jobs");
}

/// Every crate is run, and a crate that fails fails the command, whichever it is (the hand mutants that report success when one crate of
/// two failed, or lose its problem, made no test fail).
#[test]
fn a_crate_that_fails_fails_the_command_and_the_others_are_still_run() {
    let repo = repo_with_harnesses("kani-prove-fail", &["a", "b"], &[]);
    for failing in ["crates/a", "crates/b"] {
        let (result, calls) =
            prove_through(None, repo.path(), |dir| Ok(if dir == failing { (false, FAILED.to_string()) } else { (true, PROVED.to_string()) }));
        let err = result.unwrap_err();
        assert!(err.starts_with("kani: 1 of 2 crates not proved. "), "{err}");
        assert!(err.contains(&format!("{failing}: 1 failed: kani_proofs::alpha")), "{err}");
        let other = if failing == "crates/a" { "crates/b" } else { "crates/a" };
        assert!(!err.contains(other), "a crate that was proved is not named: {err}");
        assert_eq!(calls.len(), 2, "the crate after the failure is run too: {calls:?}");
    }
}

#[test]
fn every_crate_that_fails_is_named_in_the_one_error() {
    let repo = repo_with_harnesses("kani-prove-both", &["a", "b", "c"], &[]);
    let (result, calls) = prove_through(None, repo.path(), |dir| match dir {
        "crates/b" => Ok((true, PROVED.to_string())),
        "crates/a" => Ok((false, FAILED.to_string())),
        _ => Ok((true, TIMED_OUT.to_string())),
    });
    let err = result.unwrap_err();
    assert!(err.starts_with("kani: 2 of 3 crates not proved. "), "{err}");
    assert!(err.contains("crates/a: 1 failed: kani_proofs::alpha"), "{err}");
    assert!(err.contains("crates/c: 1 timed out after 1500s: kani_proofs::slow"), "{err}");
    assert!(!err.contains("crates/b"), "{err}");
    assert_eq!(calls.len(), 3);
}

/// A crate whose run could not start (cargo is not there, say) is a problem of that crate and is named.
#[test]
fn a_run_that_could_not_start_fails_the_command_naming_the_crate() {
    let repo = repo_with_harnesses("kani-prove-spawn", &["a", "b"], &[]);
    let (result, _) = prove_through(None, repo.path(), |dir| {
        if dir == "crates/b" { Err("failed to spawn cargo: not found".into()) } else { Ok((true, PROVED.to_string())) }
    });
    let err = result.unwrap_err();
    assert!(err.starts_with("kani: 1 of 2 crates not proved. crates/b: ") && err.contains("failed to spawn cargo: not found"), "{err}");
}

#[test]
fn a_proof_run_without_kani_fails_with_the_reason_and_runs_nothing() {
    let repo = repo_with_harnesses("kani-prove-nokani", &["a"], &[]);
    let (result, calls) = prove_through(Some("Kani 0.68.0 is not set up".into()), repo.path(), |_| Ok((true, PROVED.to_string())));
    assert_eq!(result, Err("cannot prove: Kani 0.68.0 is not set up".to_string()), "the command was asked for, so it fails and does not skip");
    assert!(calls.is_empty());
}

#[test]
fn a_proof_run_with_no_harness_file_in_the_repository_is_skipped() {
    let repo = crate::git_repo("kani-prove-none");
    repo.write("crates/a/src/lib.rs", "");
    let (result, calls) = prove_through(None, repo.path(), |_| Ok((true, PROVED.to_string())));
    assert_eq!(result, Ok(Outcome::Skipped("no crate has a Kani harness".into())));
    assert!(calls.is_empty());
}

/// A harness file that its crate's `lib.rs` does not declare is compiled by nothing: the run is refused before any crate is proved, and the
/// error names the crate and the fix.
#[test]
fn a_harness_file_that_is_not_declared_refuses_the_proof_run_before_anything_is_run() {
    let repo = repo_with_harnesses("kani-prove-undeclared", &["a"], &["b"]);
    let (result, calls) = prove_through(None, repo.path(), |_| Ok((true, PROVED.to_string())));
    let err = result.unwrap_err();
    assert!(err.starts_with("crates/b/src/lib.rs: `mod kani_proofs` is not under `#[cfg(kani)]`"), "{err}");
    assert!(!err.contains("crates/a"), "a crate that declares its file is not named: {err}");
    assert!(calls.is_empty(), "no crate is proved when one is undeclared: {calls:?}");
}

/// Runs `check_with` on `root` with a compile that answers by the crate's directory and notes each call.
fn check_through(
    why_not: Option<String>,
    root: &std::path::Path,
    answer: impl Fn(&str) -> Result<(), String>,
) -> (Result<Outcome, String>, Vec<String>) {
    let calls = RefCell::new(Vec::new());
    let result = check_with(why_not, root, &mut |dir| {
        calls.borrow_mut().push(dir.to_string());
        answer(dir)
    });
    (result, calls.into_inner())
}

#[test]
fn the_step_compiles_each_crates_harnesses_in_turn_and_passes() {
    let repo = repo_with_harnesses("kani-check-ok", &["b", "a"], &[]);
    let (result, calls) = check_through(None, repo.path(), |_| Ok(()));
    assert_eq!(result, Ok(Outcome::Ok));
    assert_eq!(calls, ["crates/a", "crates/b"]);
}

/// The step is the gate for a harness that no longer builds: a failure of any crate's compile fails it, with the message of the run.
#[test]
fn a_harness_that_does_not_compile_fails_the_step() {
    let repo = repo_with_harnesses("kani-check-fail", &["a", "b"], &[]);
    for failing in ["crates/a", "crates/b"] {
        let (result, _) = check_through(None, repo.path(), |dir| if dir == failing { Err(format!("{dir}: exited with code 101")) } else { Ok(()) });
        assert_eq!(result, Err(format!("{failing}: exited with code 101")));
    }
}

#[test]
fn the_step_skips_without_kani_whatever_the_crates_hold() {
    let repo = repo_with_harnesses("kani-check-nokani", &["a"], &["b"]);
    let (result, calls) = check_through(Some("Kani 0.68.0 is not set up".into()), repo.path(), |_| Ok(()));
    assert_eq!(result, Ok(Outcome::Skipped("Kani 0.68.0 is not set up".into())));
    assert!(calls.is_empty());
}

#[test]
fn the_step_skips_when_no_crate_has_a_harness_file() {
    let repo = crate::git_repo("kani-check-none");
    repo.write("crates/a/src/lib.rs", "");
    let (result, calls) = check_through(None, repo.path(), |_| Ok(()));
    assert_eq!(result, Ok(Outcome::Skipped("no crate has a Kani harness".into())));
    assert!(calls.is_empty());
}

#[test]
fn a_harness_file_that_is_not_declared_fails_the_step_before_anything_is_compiled() {
    let repo = repo_with_harnesses("kani-check-undeclared", &["a"], &["b"]);
    let (result, calls) = check_through(None, repo.path(), |_| Ok(()));
    let err = result.unwrap_err();
    assert!(err.starts_with("crates/b/src/lib.rs: `mod kani_proofs` is not under `#[cfg(kani)]`"), "{err}");
    assert!(calls.is_empty(), "{calls:?}");
}

/// Kani's `list` table of `names`, as `cargo kani list` prints it on a pipe.
fn list_of(names: &[&str]) -> String {
    let mut text = String::from(
        "Kani Rust Verifier 0.68.0 (cargo plugin)\nCBMC 6.11.0\nwarning: use of an unstable feature\n --> <crate attribute>:1:12\n  |\n1 | #![feature(register_tool)]\n  |            ^^^^^^^^^^^^^\n\nContracts:\nNo contracts or contract harnesses found.\n\n",
    );
    text.push_str("Standard Harnesses (#[kani::proof]):\n+-------+-------+--------------------+\n|       | Crate | Harness            |\n");
    text.push_str("+============================================+\n");
    for name in names {
        text.push_str(&format!("|       | calc  | {name} |\n|-------+-------+--------------------|\n"));
    }
    text.push_str(&format!("| Total |       | {}                  |\n+-------+-------+--------------------+\n", names.len()));
    text
}

/// The block of a harness that passed, as the thread prints it.
fn block(thread: usize, passed: bool) -> String {
    let verdict = if passed { "SUCCESSFUL" } else { "FAILED" };
    format!("Thread {thread}:\nVERIFICATION RESULT:\n ** 0 of 7 failed\n\nVERIFICATION:- {verdict}\nVerification Time: 0.5s\n")
}

/// `-j 2` on four harnesses: the first passed, the second and third were running or began after, and the driver was killed (`No exit code?`, on
/// the error output): no summary, no closing line, and the fourth never began.
fn died() -> String {
    format!("Thread 0: Checking harness {ALPHA}...\nThread 1: Checking harness {BETA}...\n{}Thread 0: Checking harness {GAMMA}...\n", block(0, true))
}

/// The block a run of one harness prints (`-j 1` prints no thread), with Kani's `Manual Harness Summary` and closing line after it.
fn alone_run(harness: &str, passed: bool) -> String {
    let (verdict, failures) = if passed { ("SUCCESSFUL", 0) } else { ("FAILED", 1) };
    let named = if passed { String::new() } else { format!("Verification failed for - {harness}\n") };
    format!(
        "Checking harness {harness}...\n\nVERIFICATION RESULT:\n ** {failures} of 7 failed\n\nVERIFICATION:- {verdict}\nVerification Time: 0.5s\n\nManual Harness Summary:\n{named}Complete - {} successfully verified harnesses, {failures} failures, 1 total.\n",
        1 - failures
    )
}

/// What a harness run alone prints when it passes.
fn proved_alone(harness: &str) -> String {
    alone_run(harness, true)
}

/// What a harness run alone prints when it fails.
fn failed_alone(harness: &str) -> String {
    alone_run(harness, false)
}

/// What a harness run alone prints when the driver dies again: its name, and nothing after.
fn lost_alone(harness: &str) -> String {
    format!("Checking harness {harness}...\n")
}

/// Runs the proof of `crates/a` with a runner that answers `script` for each step and notes the steps it was asked.
fn prove_scripted(script: impl Fn(Step<'_>) -> RunResult) -> (Result<Proved, String>, Vec<String>) {
    let steps = RefCell::new(Vec::new());
    let result = prove_crate("crates/a", 2, &mut |dir, step| {
        assert_eq!(dir, "crates/a");
        steps.borrow_mut().push(format!("{step:?}"));
        script(step)
    });
    (result, steps.into_inner())
}

/// The script of a crate with four harnesses whose first run is `first`, and in which each harness is proved alone unless `alone` says otherwise.
fn four(first: RunResult, alone: impl Fn(&str) -> RunResult) -> impl Fn(Step<'_>) -> RunResult {
    move |step| match step {
        Step::All(_) => first.clone(),
        Step::List => Ok((true, list_of(&[ALPHA, BETA, GAMMA, DELTA]))),
        Step::Alone(harness) => alone(harness),
    }
}

#[test]
fn a_run_that_is_whole_is_judged_as_before_and_starts_no_second_process() {
    let (result, steps) = prove_scripted(|_| Ok((true, GOOD.to_string())));
    assert_eq!(result, Ok(Proved { harnesses: 2, alone: vec![] }));
    assert_eq!(steps, ["All(2)"], "a healthy run asks nothing else of cargo kani");
    for text in [GOOD, FAILED, TIMED_OUT, UNREACHED, FAILED_WITH_COVERS] {
        assert!(read_report(text).is_whole(), "{text}");
    }
}

#[test]
fn a_run_with_a_harness_without_a_result_is_not_whole() {
    assert!(!read_report(&died()).is_whole(), "no closing line");
    let missing = format!(
        "Thread 0: Checking harness {ALPHA}...\nThread 1: Checking harness {BETA}...\n{}Complete - 2 successfully verified harnesses, 0 failures, 2 total.\n",
        block(0, true)
    );
    assert!(!read_report(&missing).is_whole(), "a block that never came");
    let recount = GOOD.replace("2 total", "3 total");
    assert!(!read_report(&recount).is_whole(), "the closing line counts a harness that was never begun");
    let report = read_report(&died());
    assert_eq!((report.started.len(), report.finished.len()), (3, 1));
    assert_eq!(report.passed().collect::<Vec<_>>(), [ALPHA]);
}

/// The lost results are the lost harnesses and no more: the first harness's result stands, and the three others, one of which never began, each
/// run alone, in the order of Kani's list, with one job.
#[test]
fn a_driver_that_died_costs_only_the_harnesses_without_a_result() {
    let (result, steps) = prove_scripted(four(Ok((false, died())), |h| Ok((true, proved_alone(h)))));
    assert_eq!(result, Ok(Proved { harnesses: 4, alone: vec![BETA.into(), GAMMA.into(), DELTA.into()] }));
    assert_eq!(steps, ["All(2)", "List", "Alone(\"kani_proofs::beta\")", "Alone(\"kani_proofs::gamma\")", "Alone(\"kani_proofs::delta\")"]);
}

#[test]
fn a_driver_that_died_before_any_harness_began_runs_the_whole_list_alone() {
    let (result, steps) = prove_scripted(four(Ok((false, String::new())), |h| Ok((true, proved_alone(h)))));
    assert_eq!(result.map(|p| p.harnesses), Ok(4));
    assert_eq!(steps.len(), 6, "{steps:?}");
}

/// A result already read stands, a failure too: it is not run again, and it is named.
#[test]
fn a_result_that_was_read_stands_and_a_failure_in_it_fails_the_crate() {
    let first = format!("Thread 0: Checking harness {ALPHA}...\nThread 1: Checking harness {BETA}...\n{}", block(0, false));
    let (result, steps) = prove_scripted(four(Ok((false, first)), |h| Ok((true, proved_alone(h)))));
    let err = result.unwrap_err();
    assert!(err.starts_with("crates/a: ") && err.contains("1 failed: kani_proofs::alpha"), "{err}");
    assert!(!err.contains("beta") && !err.contains("gamma") && !err.contains("delta"), "{err}");
    assert!(!steps.iter().any(|s| s.contains("alpha")), "alpha has its result: {steps:?}");
    assert_eq!(steps.len(), 5, "the others were still run, one at a time: {steps:?}");
}

#[test]
fn a_harness_that_fails_alone_fails_the_crate_by_name() {
    let alone = |h: &str| Ok((h != GAMMA, if h == GAMMA { failed_alone(h) } else { proved_alone(h) }));
    let (result, _) = prove_scripted(four(Ok((false, died())), alone));
    let err = result.unwrap_err();
    assert!(err.starts_with("crates/a: ") && err.contains("1 failed: kani_proofs::gamma"), "{err}");
    assert!(!err.contains("alpha") && !err.contains("beta") && !err.contains("delta"), "{err}");
    assert!(!err.contains("without an answer"), "a harness that answered is not one that ended without: {err}");
}

#[test]
fn a_harness_with_no_result_alone_fails_by_name_with_words_about_the_solver_and_memory() {
    let alone = |h: &str| if h == GAMMA { Ok((false, lost_alone(h))) } else { Ok((true, proved_alone(h))) };
    let (result, _) = prove_scripted(four(Ok((false, died())), alone));
    let err = result.unwrap_err();
    assert!(err.starts_with("crates/a: 1 gave no result even when run alone"), "{err}");
    assert!(err.contains("the solver ended without an answer") && err.contains("memory") && err.ends_with(GAMMA), "{err}");
    assert!(!err.contains("beta") && !err.contains("delta"), "a harness that was proved alone is not named: {err}");
    // A run that could not start says so, and is not told as a solver that ended without an answer.
    let spawn = |h: &str| if h == GAMMA { Err("failed to spawn cargo: not found".into()) } else { Ok((true, proved_alone(h))) };
    let (result, _) = prove_scripted(four(Ok((false, died())), spawn));
    let err = result.unwrap_err();
    assert!(err.contains("kani_proofs::gamma could not be run alone: failed to spawn cargo: not found"), "{err}");
    assert!(!err.contains("without an answer"), "{err}");
}

/// A harness whose own name is the start of another's is told apart by its whole name, in the lost set and in the run.
#[test]
fn a_name_that_starts_another_runs_alone_by_its_whole_name() {
    let (short, long) = ("kani_proofs::a", "kani_proofs::a_longer");
    for (done, lost) in [(long, short), (short, long)] {
        let first = format!("Thread 0: Checking harness {done}...\nThread 1: Checking harness {lost}...\n{}", block(0, true));
        let (result, steps) = prove_scripted(|step| match step {
            Step::All(_) => Ok((false, first.clone())),
            Step::List => Ok((true, list_of(&[short, long]))),
            Step::Alone(h) => Ok((true, proved_alone(h))),
        });
        assert_eq!(result, Ok(Proved { harnesses: 2, alone: vec![lost.into()] }), "{done} is done and {lost} is lost");
        assert_eq!(steps, ["All(2)".to_string(), "List".into(), format!("Alone({lost:?})")]);
    }
    let args = args_of(&alone_command("crates/calc", long));
    let tail: Vec<&str> = args.iter().map(String::as_str).rev().take(3).collect();
    assert_eq!(tail, ["--exact", long, "--harness"], "{args:?}");
}

/// Kani's result is read and not its exit: an output that names a harness and gives it no result is a lost harness, whatever the exit says.
#[test]
fn an_output_with_a_harness_missing_and_an_exit_of_success_does_not_pass() {
    let lost = format!(
        "Thread 0: Checking harness {ALPHA}...\nThread 1: Checking harness {BETA}...\nThread 2: Checking harness {GAMMA}...\n{}{}Complete - 2 successfully verified harnesses, 0 failures, 3 total.\n",
        block(0, true),
        block(1, true)
    );
    assert_eq!(judge("crates/a", true, &lost), Ok(2), "what was left of it would pass");
    let script = |alone_ok: bool| {
        let lost = lost.clone();
        move |step: Step<'_>| match step {
            Step::All(_) => Ok((true, lost.clone())),
            Step::List => Ok((true, list_of(&[ALPHA, BETA, GAMMA]))),
            Step::Alone(h) => Ok((true, if alone_ok { proved_alone(h) } else { lost_alone(h) })),
        }
    };
    let (result, steps) = prove_scripted(script(false));
    let err = result.unwrap_err();
    assert!(err.contains("1 gave no result even when run alone") && err.ends_with(GAMMA), "{err}");
    assert_eq!(steps, ["All(2)", "List", "Alone(\"kani_proofs::gamma\")"]);
    let (result, _) = prove_scripted(script(true));
    assert_eq!(result, Ok(Proved { harnesses: 3, alone: vec![GAMMA.into()] }));
}

/// With no list to say what the crate holds and no harness begun, the run did not get so far and its first verdict has the words for that.
#[test]
fn a_crash_before_any_harness_began_and_no_list_is_judged_as_before() {
    let (result, steps) = prove_scripted(|step| match step {
        Step::All(_) => Ok((false, "error: could not compile `diacraft-calc`\n".into())),
        _ => Ok((false, String::new())),
    });
    assert!(result.unwrap_err().contains("named no harness"));
    assert_eq!(steps, ["All(2)", "List"], "nothing is run alone when nothing is known to run");
}

/// A list that cannot be had leaves the harnesses that never began unknown: the harnesses the run began are run alone, and the crate still fails.
#[test]
fn a_list_that_cannot_be_had_fails_the_crate_after_the_harnesses_that_began_were_run() {
    let (result, steps) = prove_scripted(|step| match step {
        Step::All(_) => Ok((false, died())),
        Step::List => Ok((false, String::new())),
        Step::Alone(h) => Ok((true, proved_alone(h))),
    });
    let err = result.unwrap_err();
    assert!(err.contains("list of the crate's harnesses could not be had"), "{err}");
    assert_eq!(steps, ["All(2)", "List", "Alone(\"kani_proofs::beta\")", "Alone(\"kani_proofs::gamma\")"]);
}

#[test]
fn a_harness_proved_alone_counts_as_proved_and_the_summary_names_it() {
    let crates = vec!["crates/a".to_string(), "crates/b".to_string()];
    let proof = prove_crates(&crates, 2, &mut |dir, step| match (dir, step) {
        ("crates/a", Step::All(_)) => Ok((false, died())),
        ("crates/a", Step::List) => Ok((true, list_of(&[ALPHA, BETA, GAMMA]))),
        (_, Step::Alone(h)) => Ok((true, proved_alone(h))),
        _ => Ok((true, GOOD.to_string())),
    });
    assert_eq!(proof.problems, Vec::<String>::new());
    assert_eq!((proof.proved, proof.alone.len()), (5, 2));
    let text = summary(&proof, &crates);
    assert!(text.starts_with("kani: 5 harnesses proved in 2 crates (crates/a, crates/b)"), "{text}");
    assert!(text.contains("2 of them needed a run of their own") && text.contains("crates/a: kani_proofs::beta, kani_proofs::gamma"), "{text}");
    let clean = Proof { proved: 2, ..Proof::default() };
    assert_eq!(summary(&clean, &crates[..1]), "kani: 2 harnesses proved in 1 crates (crates/a)", "a healthy run's line is the old one");
}

#[test]
fn a_crate_that_lost_results_fails_the_command_naming_its_harness_and_the_others_are_proved() {
    let repo = repo_with_harnesses("kani-prove-lost", &["a", "b"], &[]);
    let result = prove_with(None, repo.path(), 3, &mut |dir, step| match (dir, step) {
        ("crates/a", Step::All(_)) => Ok((false, died())),
        ("crates/a", Step::List) => Ok((true, list_of(&[ALPHA, BETA, GAMMA]))),
        ("crates/a", Step::Alone(h)) if h == GAMMA => Ok((false, lost_alone(h))),
        (_, Step::Alone(h)) => Ok((true, proved_alone(h))),
        _ => Ok((true, GOOD.to_string())),
    });
    let err = result.unwrap_err();
    assert!(err.starts_with("kani: 1 of 2 crates not proved. crates/a: 1 gave no result even when run alone"), "{err}");
    assert!(err.ends_with(GAMMA) && !err.contains("crates/b"), "{err}");
}

#[test]
fn the_list_is_read_from_kanis_table_and_the_runs_commands_are_what_they_say() {
    assert_eq!(read_list(&list_of(&[ALPHA, BETA])), [ALPHA, BETA]);
    assert_eq!(read_list(&list_of(&[])), Vec::<String>::new());
    assert_eq!(read_list("Standard Harnesses (#[kani::proof]):\nNo standard harnesses were found.\n"), Vec::<String>::new());
    assert_eq!(read_list(""), Vec::<String>::new());
    assert_eq!(args_of(&list_command("crates/calc")), ["kani", "-p", "diacraft-calc", "--manifest-path", "Cargo.toml", "list"]);
    let args = args_of(&alone_command("crates/calc", ALPHA));
    assert_eq!(args[..args.len() - 3], args_of(&prove_command("crates/calc", 1)), "the same run as the crate's, with one job");
}

/// `cargo kani list` takes its unstable features from its own options only, so those a crate's manifest turns on go on its command line.
/// Container's harnesses stub functions, and its list failed without `-Z stubbing`.
#[test]
fn the_list_passes_the_unstable_features_of_the_crates_manifest() {
    let dir = crate::TempDir::new("kani-list-flags");
    dir.write(
        "Cargo.toml",
        "[package]\nname = \"x\"\n\n[package.metadata.kani.flags]\nunstable = [\"stubbing\", \"unstable-options\"]\ncbmc-args = [\"--unwindset\", \"memcmp.0:12\"]\n\n[package.metadata.kani.unstable]\nfunction-contracts = true\nc-ffi = false\nstubbing = true\n",
    );
    let path = dir.path().to_str().expect("a UTF-8 path");
    let expected =
        ["kani", "-p", "x", "--manifest-path", "Cargo.toml", "list", "-Z", "stubbing", "-Z", "unstable-options", "-Z", "function-contracts"];
    assert_eq!(args_of(&list_command(path)), expected);
}

/// The repository's own crates, as their manifests have it today: container turns stubbing on, units turns nothing on.
#[test]
fn the_list_of_a_crate_of_the_repository_follows_its_manifest() {
    assert_eq!(
        args_of(&list_command("crates/container")),
        ["kani", "-p", "diacraft-container", "--manifest-path", "Cargo.toml", "list", "-Z", "stubbing"]
    );
    assert_eq!(args_of(&list_command("crates/units")), ["kani", "-p", "diacraft-units", "--manifest-path", "Cargo.toml", "list"]);
}

/// `cargo kani` puts the `[package.metadata.kani.flags]` of the manifest it is given on its command line, and `list` refuses a `cbmc-args` among
/// them ("unexpected argument '--cbmc-args' found"). The odg crate's manifest has one, so its list names the crate with `-p` from the workspace's
/// manifest, which has no such flags, and not by the crate's own.
#[test]
fn the_list_of_a_crate_whose_manifest_gives_cbmc_args_is_not_pointed_at_that_manifest() {
    let args = args_of(&list_command("crates/odg"));
    assert_eq!(args, ["kani", "-p", "diacraft-odg", "--manifest-path", "Cargo.toml", "list", "-Z", "stubbing", "-Z", "unstable-options"]);
}

/// A manifest that is missing or does not read adds nothing: `cargo kani` then says what is wrong with it.
#[test]
fn a_manifest_that_does_not_read_adds_no_flag_to_the_list() {
    let dir = crate::TempDir::new("kani-list-broken");
    dir.write("Cargo.toml", "[package\n");
    let path = dir.path().to_str().expect("a UTF-8 path");
    assert_eq!(args_of(&list_command(path)).last().map(String::as_str), Some("list"));
    let none = dir.path().join("missing");
    assert_eq!(args_of(&list_command(none.to_str().expect("a UTF-8 path"))).last().map(String::as_str), Some("list"));
}

// --- the harness table written into a page ---

/// A scratch repository with two crates: `crates/a` has two proofs and `crates/b` has one.
fn table_repo(tag: &str) -> crate::TempDir {
    let repo = crate::git_repo(tag);
    repo.write("crates/a/src/lib.rs", "#[cfg(kani)]\nmod kani_proofs;\n");
    repo.write("crates/a/src/kani_proofs.rs", "#[kani::proof]\nfn one() {}\n#[kani::proof]\nfn two() {}\n");
    repo.write("crates/b/src/lib.rs", "#[cfg(kani)]\nmod kani_proofs;\n");
    repo.write("crates/b/src/kani_proofs.rs", "#[kani::proof]\nfn one() {}\n");
    repo
}

#[test]
fn write_table_replaces_only_what_lies_between_the_markers() {
    let repo = table_repo("kani-table-write");
    let page = repo.path().join("proofs.md");
    repo.write("proofs.md", "# Proofs\n\nBefore.\n\n<!-- generated: proofs -->\nold text\n<!-- end generated -->\n\nAfter.\n");
    assert_eq!(write_table(repo.path(), &page), Ok(()));
    let expected = format!("# Proofs\n\nBefore.\n\n<!-- generated: proofs -->\n{TABLE}\n<!-- end generated -->\n\nAfter.\n");
    assert_eq!(std::fs::read_to_string(&page).unwrap(), expected);
    assert_eq!(check_table(repo.path(), &page), Ok(()));
    assert_eq!(write_table(repo.path(), &page), Ok(()));
    assert_eq!(std::fs::read_to_string(&page).unwrap(), expected, "writing again leaves the page as it was");
}

#[test]
fn a_page_that_lacks_a_marker_fails_with_an_error_naming_it() {
    let repo = table_repo("kani-table-markers");
    let page = repo.path().join("proofs.md");
    repo.write("proofs.md", "# Proofs\n\nNo markers here.\n");
    let err = write_table(repo.path(), &page).unwrap_err();
    assert!(err.contains(&page.display().to_string()) && err.contains("<!-- generated: proofs -->"), "{err}");
    repo.write("proofs.md", "<!-- generated: proofs -->\nno end marker\n");
    let err = check_table(repo.path(), &page).unwrap_err();
    assert!(err.contains(&page.display().to_string()) && err.contains("<!-- end generated -->"), "{err}");
}

#[test]
fn check_table_fails_when_a_count_in_the_table_differs() {
    let repo = table_repo("kani-table-check");
    let page = repo.path().join("proofs.md");
    repo.write("proofs.md", "<!-- generated: proofs -->\n<!-- end generated -->\n");
    assert_eq!(write_table(repo.path(), &page), Ok(()));
    assert_eq!(check_table(repo.path(), &page), Ok(()));
    let text = std::fs::read_to_string(&page).unwrap();
    let changed = text.replace("| crates/a | 2 |", "| crates/a | 9 |");
    assert_ne!(changed, text);
    repo.write("proofs.md", &changed);
    let err = check_table(repo.path(), &page).unwrap_err();
    assert!(err.contains(&page.display().to_string()), "{err}");
    let changed = text.replace("| **Total** | **3** |", "| **Total** | **4** |");
    assert_ne!(changed, text);
    repo.write("proofs.md", &changed);
    let err = check_table(repo.path(), &page).unwrap_err();
    assert!(err.contains(&page.display().to_string()), "{err}");
}

/// The page modes write and check `docs/proofs.md` under the root, and refuse a scan that found fewer crates than the floor.
#[test]
fn the_page_modes_refuse_a_scan_below_its_floor() {
    let repo = table_repo("kani-page-floor");
    repo.write(PAGE, "# Proofs\n\n<!-- generated: proofs -->\n<!-- end generated -->\n");
    assert_eq!(write_page(repo.path(), 2), Ok(()));
    assert_eq!(
        std::fs::read_to_string(repo.path().join(PAGE)).unwrap(),
        format!("# Proofs\n\n<!-- generated: proofs -->\n{TABLE}\n<!-- end generated -->\n")
    );
    assert_eq!(check_page(repo.path(), 2), Ok(()));
    for err in [check_page(repo.path(), 3).unwrap_err(), write_page(repo.path(), 3).unwrap_err()] {
        assert!(err.contains("2 crates") && err.contains("3"), "{err}");
    }
}

/// The page check names the command that writes the table when a count is stale.
#[test]
fn the_page_check_names_kani_list_write_when_the_table_is_stale() {
    let repo = table_repo("kani-page-stale");
    repo.write(PAGE, &format!("<!-- generated: proofs -->\n{}\n<!-- end generated -->\n", TABLE.replace("| crates/b | 1 |", "| crates/b | 5 |")));
    let err = check_page(repo.path(), 2).unwrap_err();
    assert!(err.contains("`cargo xtask kani --list --write`") && err.contains("proofs.md"), "{err}");
}

/// The proofs page holds the harness table of today's tree, which finds at least the floor of crates.
#[test]
fn the_proofs_page_holds_todays_harness_table() {
    assert_eq!(check_page(&xtask::root(), MIN_CRATES), Ok(()));
}
