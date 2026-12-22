//! `cargo xtask kani`, and the `kani check` step of `ci`: the Kani proofs of the repository.
//!
//! A source file declares its harnesses under `#[cfg(kani)]`, so no ordinary build, clippy or test compiles them ([`find_harnesses`]). So the gate
//! has two parts:
//!
//! - `ci` compiles them ([`check`]), so that a harness that does not build fails the gate;
//! - `cargo xtask kani` proves them ([`prove`]). It takes hours, so it is no step of `ci`.
//!
//! docs/proofs.md says where the harnesses live, how a run goes, and what fails or skips it.

mod declarations;
pub(crate) mod find;
mod recover;

pub use declarations::{Declaration, declarations};
pub use find::{Harnessed, find_harnesses, listing, markdown_table};
pub use recover::{Proved, Runner, Step, alone_command, list_command, prove_crate, read_list};

use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::ci::Outcome;

/// The Kani release the harnesses are written for and the gate runs. What Kani models and the words of its output, which [`read_report`] reads,
/// change between releases.
pub const VERSION: &str = "0.68.0";

/// The name of a harness file, beside the code or under `kani-tests/`.
pub const HARNESS_FILE: &str = "kani_proofs.rs";

/// The time one harness may take (`--harness-timeout`). Most harnesses take a minute at most on a quiet machine, but the GDI `restore` of
/// metafile takes 476 s alone and the zip64 directory proof of container 1,114 s alone, so the limit is 1,500 s
/// (the owner's ruling (a), 2026-12-13); the rest is for a busy machine.
pub const HARNESS_TIMEOUT: &str = "1500s";

/// The install steps, for a message.
pub const INSTALL: &str = "cargo install --locked kani-verifier --version 0.68.0, then cargo kani setup";

/// The page that holds the harness table, from the root of the repository.
pub const PAGE: &str = "docs/proofs.md";

/// The fewest crates with harnesses the scan of the repository finds, just under its count: a scan that lost crates fails the check.
pub const MIN_CRATES: usize = 34;

/// The harnesses `cargo xtask kani` proves at once unless `-j` says otherwise. Each is a CBMC process of its own and some take a few
/// gigabytes, and the machine is shared: the default is modest. (`cargo kani -j` alone would take the machine's every thread.)
pub const DEFAULT_JOBS: usize = 4;

const USAGE: &str = "usage: cargo xtask kani [-j N | --jobs N | --list [--markdown | --write | --check | --write-table FILE | --check-table FILE]]";

const NO_CRATES: &str = "no crate has a Kani harness";

/// The opening and closing markers of the harness table in a page.
const TABLE_START: &str = "<!-- generated: proofs -->";
const TABLE_END: &str = "<!-- end generated -->";

/// What `cargo xtask kani` is asked to do.
#[derive(Debug, PartialEq, Eq)]
pub enum Request {
    /// Prove every harness, this many at a time.
    Prove(usize),
    /// Show the crates and their harnesses, proving nothing.
    List,
    /// Show the crates and their harnesses as a Markdown table.
    ListMarkdown,
    /// Write the Markdown table into the file between its markers.
    WriteTable(String),
    /// Fail when the file's Markdown table does not match the sources.
    CheckTable(String),
    /// Write the Markdown table into `docs/proofs.md`.
    WritePage,
    /// Fail when the table of `docs/proofs.md` does not match the sources.
    CheckPage,
}

/// What a proof run of one crate printed, read from its terse output.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Report {
    /// The harnesses Kani counted as verified, and in all, from its closing `Complete - ...` line (`None` when it printed none).
    pub verified: Option<usize>,
    /// See `verified`.
    pub total: Option<usize>,
    /// The harnesses Kani lists as failed, a timed-out one among them. A failed block counts too, so a run whose driver died before it wrote its summary
    /// still names them.
    pub failed: Vec<String>,
    /// The harnesses Kani began (a `Checking harness` line), in the order it began them.
    pub started: Vec<String>,
    /// The harnesses that have a result: a `VERIFICATION:-` line in a thread's block, or a name in the summary of failures.
    pub finished: Vec<String>,
    /// The harnesses whose time ran out.
    pub timed_out: Vec<String>,
    /// The harnesses with a `kani::cover!` that no input reaches: such a proof may hold for no input at all.
    pub unreached: Vec<String>,
}

/// What the proof of the crates came to: the harnesses proved, those of them that needed a run of their own (crate and harness), and the problem
/// of each crate that was not proved.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Proof {
    pub proved: usize,
    pub alone: Vec<(String, String)>,
    pub problems: Vec<String>,
}

/// What a run of `cargo kani` came to: whether it exited successfully and what it printed, or why it could not be run.
pub type RunResult = Result<(bool, String), String>;

impl Report {
    /// Whether the run reached Kani's closing line and everything it printed adds up: the closing line counts the harnesses that were begun, and each of
    /// them has a result. A run that is not whole lost something (the driver died, or a block never came), and must not be judged by what is left.
    pub fn is_whole(&self) -> bool {
        let (Some(verified), Some(total)) = (self.verified, self.total) else { return false };
        self.started.len() == total
            && self.finished.len() == total
            && self.started.iter().all(|h| self.finished.contains(h))
            && verified.checked_add(self.failed.len()) == Some(total)
    }

    /// The harnesses that have a result and passed it: the ones the run proved, apart from their covers.
    pub fn passed(&self) -> impl Iterator<Item = &String> {
        self.finished.iter().filter(|h| !self.failed.contains(h))
    }
}

/// The version `cargo kani --version` printed, from its output (`Kani Rust Verifier 0.68.0 (cargo plugin)` on the first line).
pub fn installed_version(output: &str) -> Option<&str> {
    let rest = output.lines().find_map(|l| l.trim().strip_prefix("Kani Rust Verifier "))?;
    rest.split_whitespace().next()
}

/// Why Kani cannot be used, or `None` when it can. `output` is what `cargo kani --version` printed, or `None` when it did not run.
pub fn unavailable(output: Option<&str>) -> Option<String> {
    match output.map(installed_version) {
        None | Some(None) => Some(format!("`cargo kani --version` failed, so Kani is not installed ({INSTALL})")),
        Some(Some(VERSION)) => None,
        Some(Some(other)) => Some(format!("Kani {other} is installed and the proofs are for {VERSION} ({INSTALL})")),
    }
}

/// What `cargo kani --version` printed, or `None` when the command did not run or failed.
fn version_output() -> Option<String> {
    let out = crate::cargo().args(["kani", "--version"]).output().ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

/// Where `cargo kani setup` puts this release, the folder Kani looks for before it runs: `$KANI_HOME/kani-VERSION` when `KANI_HOME` is set (to anything, an
/// empty value too, as Kani reads it), else `$HOME/.kani/kani-VERSION`. `None` when there is nowhere to look.
pub fn setup_dir(kani_home: Option<&str>, home: Option<&str>) -> Option<PathBuf> {
    let base = match kani_home {
        Some(dir) => PathBuf::from(dir),
        None => Path::new(home?).join(".kani"),
    };
    Some(base.join(format!("kani-{VERSION}")))
}

/// Why Kani cannot be used on this machine, or `None` when it can. `kani_home` and `home` are the environment's `KANI_HOME` and `HOME`, and `version` runs
/// `cargo kani --version` and gives its output.
///
/// `version` is not run unless the release's folder ([`setup_dir`]) is there. `cargo kani` runs Kani's first-time setup before anything else, `--version`
/// included, and that is a download of about 485 MB: a gate step that only wants to know whether it can run must not start it. A machine that has not run
/// `cargo kani setup` is skipped, with the way to set it up.
pub fn machine_unavailable(kani_home: Option<&str>, home: Option<&str>, version: impl FnOnce() -> Option<String>) -> Option<String> {
    let Some(dir) = setup_dir(kani_home, home) else {
        return Some(format!("cannot tell whether Kani {VERSION} is set up, as neither KANI_HOME nor HOME is set ({INSTALL})"));
    };
    if !dir.exists() {
        return Some(format!("Kani {VERSION} is not set up: {} is missing, and `cargo kani --version` would download it ({INSTALL})", dir.display()));
    }
    unavailable(version().as_deref())
}

/// [`machine_unavailable`] for this machine's environment.
fn this_machine_unavailable() -> Option<String> {
    let (kani_home, home) = (std::env::var("KANI_HOME").ok(), std::env::var("HOME").ok());
    machine_unavailable(kani_home.as_deref(), home.as_deref(), version_output)
}

/// `cargo kani` on one crate, in the root. `--manifest-path` and not `-p`: Kani reads a crate's `[package.metadata.kani.flags]` only for the
/// package it is run in or pointed at, and `-p` from the workspace root ignores them. The other arguments are the ones the proof run adds.
fn kani_in(dir: &str) -> Command {
    let mut c = crate::cargo();
    c.args(["kani", "--manifest-path"]).arg(format!("{dir}/Cargo.toml"));
    c
}

/// The proof run of one crate: its harnesses on `jobs` threads, in the terse format (the only one that can run in parallel), each with a time
/// limit (`--harness-timeout` needs `-Z unstable-options`).
pub fn prove_command(dir: &str, jobs: usize) -> Command {
    let mut c = kani_in(dir);
    c.args(["-j", &jobs.to_string(), "--output-format=terse", "-Z", "unstable-options", "--harness-timeout", HARNESS_TIMEOUT]);
    c
}

/// The compile-only run of one crate: every harness is built, none is proved.
pub fn codegen_command(dir: &str) -> Command {
    let mut c = kani_in(dir);
    c.args(["-Z", "unstable-options", "--only-codegen"]);
    c
}

/// The request of the arguments after `kani`: `--list`, or what [`parse_jobs`] reads.
pub fn parse_request(args: &[&str]) -> Result<Request, String> {
    match args {
        ["--list"] => Ok(Request::List),
        ["--list", "--markdown"] => Ok(Request::ListMarkdown),
        ["--list", "--write-table", file] if !file.is_empty() => Ok(Request::WriteTable((*file).to_owned())),
        ["--list", "--check-table", file] if !file.is_empty() => Ok(Request::CheckTable((*file).to_owned())),
        ["--list", "--write"] => Ok(Request::WritePage),
        ["--list", "--check"] => Ok(Request::CheckPage),
        ["--list", ..] => Err(USAGE.into()),
        _ => parse_jobs(args).map(Request::Prove),
    }
}

/// The harnesses to prove at once, from the arguments after `kani`: none gives [`DEFAULT_JOBS`], and `-j N` or `--jobs N` (`N` at least 1) gives `N`.
pub fn parse_jobs(args: &[&str]) -> Result<usize, String> {
    match args {
        [] => Ok(DEFAULT_JOBS),
        ["-j" | "--jobs", n] => match n.parse::<usize>() {
            Ok(n) if n >= 1 => Ok(n),
            _ => Err(format!("`{n}` is not a number of jobs of 1 or more\n{USAGE}")),
        },
        _ => Err(USAGE.into()),
    }
}

/// The harness name in a `Checking harness NAME...` line.
fn checking(rest: &str) -> Option<&str> {
    rest.strip_prefix("Checking harness ").map(|name| name.trim_end().trim_end_matches("..."))
}

/// Splits a `Thread N: rest` line into the thread and the rest; a line with no such prefix has no thread.
fn split_thread(line: &str) -> (Option<&str>, &str) {
    let Some(after) = line.strip_prefix("Thread ") else { return (None, line) };
    match after.split_once(':') {
        Some((n, rest)) if !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()) => (Some(n), rest.trim_start()),
        _ => (None, line),
    }
}

/// The count `N` of `N of M cover properties satisfied` and `M`, in a line of Kani's result. Kani may add `(2 unreachable)` after it.
fn cover_counts(line: &str) -> Option<(usize, usize)> {
    let rest = line.trim().strip_prefix("** ")?;
    let (counts, _) = rest.split_once(" cover properties satisfied")?;
    let (n, m) = counts.split_once(" of ")?;
    Some((n.trim().parse().ok()?, m.trim().parse().ok()?))
}

/// The counts of the closing `Complete - N successfully verified harnesses, M failures, T total.` line: `(N, T)`.
fn completed(line: &str) -> Option<(usize, usize)> {
    let rest = line.trim().strip_prefix("Complete - ")?;
    let verified = rest.split_whitespace().next()?.parse().ok()?;
    let total = rest.trim_end_matches('.').rsplit(", ").next()?.split_whitespace().next()?.parse().ok()?;
    Some((verified, total))
}

/// Adds `name` to `list` unless it is there: Kani names a failed harness twice, in its block and in its summary.
fn push_new(list: &mut Vec<String>, name: &str) {
    if !list.iter().any(|n| n == name) {
        list.push(name.to_owned());
    }
}

/// Reads the terse output of a proof run. A harness's result comes as a block that starts at a `Thread N:` line (the harness it belongs
/// to is the one `Thread N: Checking harness ...` named), so each line is read against the thread that last spoke.
pub fn read_report(output: &str) -> Report {
    let mut report = Report::default();
    // The harness each thread is checking, and the thread that last spoke ("" when the output has no threads: a run of one).
    let mut harness_of: HashMap<&str, &str> = HashMap::new();
    let mut thread = "";
    for line in output.lines() {
        let (spoke, rest) = split_thread(line);
        if let Some(t) = spoke {
            thread = t;
        }
        if let Some(name) = checking(rest) {
            harness_of.insert(thread, name);
            push_new(&mut report.started, name);
        } else if let Some(name) = rest.trim().strip_prefix("Verification failed for - ") {
            push_new(&mut report.failed, name);
            push_new(&mut report.finished, name);
        } else if let Some(verdict) = rest.trim().strip_prefix("VERIFICATION:- ") {
            // The line that ends a harness's block, so the harness has its result.
            if let Some(name) = harness_of.get(thread) {
                push_new(&mut report.finished, name);
                if verdict.starts_with("FAILED") {
                    push_new(&mut report.failed, name);
                }
            }
        } else if let Some((n, m)) = cover_counts(rest) {
            if n < m {
                report.unreached.extend(harness_of.get(thread).map(|h| (*h).to_owned()));
            }
        } else if rest.contains("CBMC timed out") {
            report.timed_out.extend(harness_of.get(thread).map(|h| (*h).to_owned()));
        } else if let Some((verified, total)) = completed(rest) {
            report.verified = Some(verified);
            report.total = Some(total);
        }
    }
    report
}

/// What a report says is wrong: the harnesses that failed, timed out, or have a `kani::cover!` that no input reaches. Empty when there is none.
pub fn problems_of(report: &Report) -> Vec<String> {
    let mut problems: Vec<String> = Vec::new();
    let failed: Vec<&String> = report.failed.iter().filter(|f| !report.timed_out.contains(f)).collect();
    if !failed.is_empty() {
        problems.push(format!("{} failed: {}", failed.len(), failed.iter().map(|f| f.as_str()).collect::<Vec<_>>().join(", ")));
    }
    if !report.timed_out.is_empty() {
        problems.push(format!(
            "{} timed out after {HARNESS_TIMEOUT}: {} (constrain the inputs or try `#[kani::solver(kissat)]`; docs/proofs.md)",
            report.timed_out.len(),
            report.timed_out.join(", ")
        ));
    }
    // A harness that failed (or timed out) stopped short of some of its covers, and is already named: only the ones that passed are told apart here.
    let unreached: Vec<&String> = report.unreached.iter().filter(|h| !report.failed.contains(h)).collect();
    if !unreached.is_empty() {
        problems.push(format!(
            "{} with a `kani::cover!` that no input reaches (an assumption left nothing, or the code no longer takes that path, so the proof says nothing \
             there): {}",
            unreached.len(),
            unreached.iter().map(|h| h.as_str()).collect::<Vec<_>>().join(", ")
        ));
    }
    problems
}

/// The verdict on a proof run of the crate in `dir`: `succeeded` is whether `cargo kani` exited successfully and `output` what it printed.
/// `Ok` is the number of harnesses proved. The error names every harness that failed, timed out or has a cover that no input reaches.
pub fn judge(dir: &str, succeeded: bool, output: &str) -> Result<usize, String> {
    let report = read_report(output);
    let mut problems = problems_of(&report);
    if problems.is_empty() && !succeeded {
        problems
            .push("`cargo kani` failed and named no harness: the crate did not compile, or Kani itself stopped (the output above says which)".into());
    }
    match (problems.is_empty(), report.verified) {
        (false, _) => Err(format!("{dir}: {}", problems.join("; "))),
        (true, Some(n)) if n > 0 => Ok(n),
        (true, _) => {
            Err(format!("{dir}: `cargo kani` verified no harness (it printed no `Complete - ...` line, or none was found): nothing was proved"))
        }
    }
}

/// Runs `cmd` with its standard output copied to `out` as it arrives (its error output goes where it goes). Returns whether it succeeded and
/// what it printed.
fn run_copying(mut cmd: Command, out: &mut dyn Write) -> RunResult {
    cmd.stdout(Stdio::piped());
    let mut child = cmd.spawn().map_err(|e| format!("failed to spawn cargo: {e}"))?;
    let mut printed = String::new();
    if let Some(stdout) = child.stdout.take() {
        let mut reader = BufReader::new(stdout);
        let mut line = Vec::new();
        loop {
            line.clear();
            match reader.read_until(b'\n', &mut line) {
                Ok(0) | Err(_) => break,
                Ok(_) => {
                    // A copy that cannot be written (a closed terminal) must not fail the run: the verdict is the exit status and the text.
                    let _ = out.write_all(&line);
                    printed.push_str(&String::from_utf8_lossy(&line));
                }
            }
        }
    }
    let status = child.wait().map_err(|e| format!("cargo did not finish: {e}"))?;
    Ok((status.success(), printed))
}

/// The crates with harnesses in the repository at `root`, each harness file checked for its declaration ([`find_harnesses`]).
fn found_in(root: &Path) -> Result<Vec<Harnessed>, String> {
    let files = crate::repo_files(root)?;
    find_harnesses(&files, |p| std::fs::read_to_string(root.join(p)).map_err(|e| format!("{p}: {e}")))
}

/// The folders of the crates to run on: those with harnesses. `Ok(vec![])` when none has any.
fn crates_to_run(root: &Path) -> Result<Vec<String>, String> {
    Ok(found_in(root)?.into_iter().map(|one| one.dir).collect())
}

/// `cargo xtask kani --list`: the crates with harnesses and the `#[kani::proof]` attributes of each, read from the sources. Nothing is built,
/// and Kani is not needed.
pub fn list() -> Result<(), String> {
    println!("{}", listing(&found_in(&crate::root())?));
    Ok(())
}

/// `cargo xtask kani --list --markdown`: the crates with harnesses and their attributes as a Markdown table, read from the sources.
pub fn list_markdown() -> Result<(), String> {
    println!("{}", markdown_table(&found_in(&crate::root())?));
    Ok(())
}

/// `text` with what lies between the table markers replaced by `table`. `file` names the text in errors.
fn replace_table(text: &str, table: &str, file: &str) -> Result<String, String> {
    let start = text.find(TABLE_START).ok_or_else(|| format!("{file}: no `{TABLE_START}` marker"))?;
    let after = start + TABLE_START.len();
    let tail_start = text
        .get(after..)
        .and_then(|rest| rest.find(TABLE_END))
        .map(|at| after + at)
        .ok_or_else(|| format!("{file}: no `{TABLE_END}` marker after `{TABLE_START}`"))?;
    let head = text.get(..after).ok_or_else(|| format!("{file}: cannot cut at `{TABLE_START}`"))?;
    let tail = text.get(tail_start..).ok_or_else(|| format!("{file}: cannot cut at `{TABLE_END}`"))?;
    Ok(format!("{head}\n{table}\n{tail}"))
}

/// Replaces the table between the markers in `file` with the harness table of `root`, leaving the rest of the file as it is.
pub fn write_table(root: &Path, file: &Path) -> Result<(), String> {
    let table = markdown_table(&found_in(root)?);
    let name = file.display().to_string();
    let text = std::fs::read_to_string(file).map_err(|e| format!("{name}: {e}"))?;
    let updated = replace_table(&text, &table, &name)?;
    std::fs::write(file, updated).map_err(|e| format!("{name}: {e}"))
}

/// Fails when the table between the markers in `file` differs from the harness table of `root`.
pub fn check_table(root: &Path, file: &Path) -> Result<(), String> {
    let table = markdown_table(&found_in(root)?);
    let name = file.display().to_string();
    let text = std::fs::read_to_string(file).map_err(|e| format!("{name}: {e}"))?;
    if replace_table(&text, &table, &name)? == text {
        Ok(())
    } else {
        Err(format!("{name}: the harness table is out of date; run `cargo xtask kani --list --write-table {name}`"))
    }
}

/// `cargo xtask kani --list --write`: writes the harness table of `root` into its page ([`PAGE`]), refused when the scan finds fewer than
/// `floor` crates with harnesses.
pub fn write_page(root: &Path, floor: usize) -> Result<(), String> {
    let table = page_table(root, floor)?;
    let file = root.join(PAGE);
    let text = std::fs::read_to_string(&file).map_err(|e| format!("{PAGE}: {e}"))?;
    let updated = replace_table(&text, &table, PAGE)?;
    std::fs::write(&file, updated).map_err(|e| format!("{PAGE}: {e}"))
}

/// The check of the page that `cargo xtask docs` and `kani --list --check` run: fails when the scan of `root` finds fewer than `floor` crates
/// with harnesses, and when the table of the page ([`PAGE`]) differs from the scan's.
pub fn check_page(root: &Path, floor: usize) -> Result<(), String> {
    let table = page_table(root, floor)?;
    let text = std::fs::read_to_string(root.join(PAGE)).map_err(|e| format!("{PAGE}: {e}"))?;
    if replace_table(&text, &table, PAGE)? == text {
        Ok(())
    } else {
        Err(format!("{PAGE}: the harness table is out of date; run `cargo xtask kani --list --write`"))
    }
}

/// The harness table of `root`, refused when the scan finds fewer than `floor` crates with harnesses.
fn page_table(root: &Path, floor: usize) -> Result<String, String> {
    let found = found_in(root)?;
    if found.len() < floor {
        return Err(format!("{PAGE}: the scan found Kani harnesses in {} crates, fewer than the {floor} the tree holds", found.len()));
    }
    Ok(markdown_table(&found))
}

/// `cargo xtask kani`: proves every harness of every crate that has one, a crate after another with `jobs` of its harnesses at a time. Every
/// crate is run, and the error lists each one that failed. A machine without Kani 0.68.0 fails with the install hint: the command was asked for.
pub fn prove(jobs: usize) -> Result<Outcome, String> {
    prove_with(this_machine_unavailable(), &crate::root(), jobs, &mut run_step)
}

/// One step of the proof of the crate in `dir` ([`Step`]), run for real: the command is shown as it starts, and the output of a proof run is copied to
/// the screen as it arrives. The list is read and not shown: it is a table the run has no use for on screen.
fn run_step(dir: &str, step: Step<'_>) -> RunResult {
    match step {
        Step::All(jobs) => {
            eprintln!("$ cargo kani --manifest-path {dir}/Cargo.toml -j {jobs} --output-format=terse --harness-timeout {HARNESS_TIMEOUT}");
            run_copying(prove_command(dir, jobs), &mut std::io::stdout())
        }
        Step::List => {
            let command = list_command(dir);
            eprintln!("$ cargo {}", command.get_args().map(|a| a.to_string_lossy()).collect::<Vec<_>>().join(" "));
            run_copying(command, &mut std::io::sink())
        }
        Step::Alone(harness) => {
            eprintln!(
                "$ cargo kani --manifest-path {dir}/Cargo.toml -j 1 --output-format=terse --harness-timeout {HARNESS_TIMEOUT} --harness {harness} --exact"
            );
            run_copying(alone_command(dir, harness), &mut std::io::stdout())
        }
    }
}

/// Proves each crate of `crates` in turn ([`prove_crate`]), all of them whatever one comes to.
pub fn prove_crates(crates: &[String], jobs: usize, run: &mut Runner<'_>) -> Proof {
    let mut proof = Proof::default();
    for dir in crates {
        match prove_crate(dir, jobs, run) {
            Ok(done) => {
                proof.proved += done.harnesses;
                proof.alone.extend(done.alone.into_iter().map(|harness| (dir.clone(), harness)));
            }
            Err(problem) => proof.problems.push(problem),
        }
    }
    proof
}

/// What `cargo xtask kani` says when every crate is proved: the count, and the harnesses that needed a run of their own, by crate.
pub fn summary(proof: &Proof, crates: &[String]) -> String {
    let mut text = format!("kani: {} harnesses proved in {} crates ({})", proof.proved, crates.len(), crates.join(", "));
    if !proof.alone.is_empty() {
        let mut by_crate: Vec<(&str, Vec<&str>)> = Vec::new();
        for (dir, harness) in &proof.alone {
            match by_crate.iter_mut().find(|(d, _)| *d == dir.as_str()) {
                Some((_, names)) => names.push(harness.as_str()),
                None => by_crate.push((dir.as_str(), vec![harness.as_str()])),
            }
        }
        let parts: Vec<String> = by_crate.iter().map(|(dir, names)| format!("{dir}: {}", names.join(", "))).collect();
        text.push_str(&format!(
            "\nkani: {} of them needed a run of their own, as the first run lost their results (memory, most likely): {}",
            proof.alone.len(),
            parts.join("; ")
        ));
    }
    text
}

/// [`prove`] with what depends on the machine passed in, so that the tests can decide it: `why_not` is why Kani cannot be used ([`machine_unavailable`]),
/// `root` the repository, and `run` does one step of the proof of the crate in a directory ([`Step`]) and gives whether `cargo kani` succeeded and what it
/// printed.
pub fn prove_with(why_not: Option<String>, root: &Path, jobs: usize, run: &mut Runner<'_>) -> Result<Outcome, String> {
    if let Some(why) = why_not {
        return Err(format!("cannot prove: {why}"));
    }
    let crates = crates_to_run(root)?;
    if crates.is_empty() {
        return Ok(Outcome::Skipped(NO_CRATES.into()));
    }
    let proof = prove_crates(&crates, jobs, run);
    if proof.problems.is_empty() {
        println!("{}", summary(&proof, &crates));
        return Ok(Outcome::Ok);
    }
    Err(format!("kani: {} of {} crates not proved. {}", proof.problems.len(), crates.len(), proof.problems.join(". ")))
}

/// The `kani check` step of `ci`: every harness is compiled by Kani's compiler, none is proved. Skipped without Kani 0.68.0, and when no crate has
/// harnesses. On 16 crates it took about 6 minutes cold and 35 s warm (measured 2026-12-03).
pub fn check() -> Result<Outcome, String> {
    check_with(this_machine_unavailable(), &crate::root(), &mut |dir| {
        crate::run(codegen_command(dir), &format!("cargo kani --manifest-path {dir}/Cargo.toml --only-codegen"))
    })
}

/// [`check`] with what depends on the machine passed in, as [`prove_with`] has it: `compile` compiles the harnesses of the crate in a directory, and its
/// error fails the step.
pub fn check_with(why_not: Option<String>, root: &Path, compile: &mut dyn FnMut(&str) -> Result<(), String>) -> Result<Outcome, String> {
    gate(why_not, || {
        let crates = crates_to_run(root)?;
        if crates.is_empty() {
            return Ok(Outcome::Skipped(NO_CRATES.into()));
        }
        for dir in &crates {
            compile(dir)?;
        }
        println!("kani check: the harnesses of {} crates compile ({})", crates.len(), crates.join(", "));
        Ok(Outcome::Ok)
    })
}

/// The step with why Kani cannot be used passed in ([`machine_unavailable`]), so the tests can set it: a machine that cannot use Kani skips (`why_not`),
/// and one that can runs `compile`.
pub fn gate(why_not: Option<String>, compile: impl FnOnce() -> Result<Outcome, String>) -> Result<Outcome, String> {
    match why_not {
        Some(why) => Ok(Outcome::Skipped(why)),
        None => compile(),
    }
}
