//! `cargo xtask layout`: every check of the layout of sources, tests and proofs, judged against the lists of exceptions.

use std::fmt::Write;
use std::path::{Path, PathBuf};

use crate::layout::ratchet::{self, Check, Finding, Verdict};
use crate::layout::repo::{FEWEST_CRATES, Repo};
use crate::layout::report::{self, FEWEST_FILES};
use crate::layout::{declarations, integration, mirror, nextest, objects, seeds, testcode};

/// The most rows with no reason that the failure of `--deny` names; the report names them all.
const MOST_NAMED_BARE: usize = 3;

/// What a run does with what it finds.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum Mode {
    /// Says what it found; it fails only when it cannot read.
    #[default]
    Report,
    /// Fails on a finding that no list holds, and on an entry with nothing found at its path.
    Deny,
    /// Lowers and drops the entries of the lists that no longer apply, and writes the lists that are not there.
    Shrink,
}

/// The repository to check and what to do, from the arguments `[--root DIR] [--deny | --shrink]`; `root` when none is named.
pub(crate) fn request(root: &Path, args: &[&str], usage: &str) -> Result<(PathBuf, Mode), String> {
    let (root, rest) = match args {
        ["--root", dir, rest @ ..] => (PathBuf::from(dir), rest),
        rest => (root.to_path_buf(), rest),
    };
    let mode = match rest {
        [] => Mode::Report,
        ["--deny"] => Mode::Deny,
        ["--shrink"] => Mode::Shrink,
        _ => return Err(usage.to_owned()),
    };
    Ok((root, mode))
}

/// Judges `findings` against the lists of `checks` under `root` and prints them, or shrinks the lists.
pub(crate) fn conclude(root: &Path, checks: &[Check], findings: &[Finding], mode: Mode, command: &str) -> Result<(), String> {
    if mode == Mode::Shrink {
        let written = ratchet::shrink(root, checks, findings)?;
        for list in &written {
            println!("wrote {list}");
        }
        println!("{} of {} lists changed", written.len(), checks.len());
        return Ok(());
    }
    let verdict = ratchet::judge(root, checks, findings)?;
    print!("{}", ratchet::render(&verdict, findings));
    if mode == Mode::Deny {
        return refusal(&verdict, command).map_or(Ok(()), Err);
    }
    Ok(())
}

/// Why `--deny` fails on `verdict`, if it does: findings that no list holds, entries with nothing found at their path, which would let
/// the path come back unseen, and entries with no reason. An entry that is only higher than what is found is a line of the report.
fn refusal(verdict: &Verdict, command: &str) -> Option<String> {
    let new = verdict.new.len();
    let gone = verdict.stale.iter().filter(|stale| stale.found == 0).count();
    let mut why = Vec::new();
    if new > 0 {
        why.push(format!("{new} findings are not in the lists of {}", ratchet::FOLDER));
    }
    if gone > 0 {
        why.push(format!("{gone} entries of the lists have nothing found at their path: `cargo xtask {command} --shrink` drops them"));
    }
    if !verdict.bare.is_empty() {
        let names: Vec<String> = verdict.bare.iter().take(MOST_NAMED_BARE).map(|bare| format!("{} {}", bare.check.name(), bare.path)).collect();
        let rest = verdict.bare.len().saturating_sub(MOST_NAMED_BARE);
        let more = if rest > 0 { format!(" and {rest} more") } else { String::new() };
        why.push(format!(
            "{} entries of the lists have no reason (a tab and the reason after the number): {}{more}",
            verdict.bare.len(),
            names.join(", ")
        ));
    }
    (!why.is_empty()).then(|| format!("{command}: {}", why.join("; ")))
}

/// The findings of the order report, and a line of its totals.
fn order(root: &Path, repo: &Repo, fewest: usize) -> Result<(Vec<Finding>, String), String> {
    let paths: Vec<String> = repo.files.iter().filter(|path| path.ends_with(".rs")).cloned().collect();
    let report = report::build(root, &paths, fewest)?;
    let finding = |path: &str, count, what: String| Finding { check: Check::Order, path: path.to_owned(), count, what };
    let mut findings: Vec<Finding> =
        report.out.iter().map(|(path, count)| finding(path, *count, format!("{count} items out of the order of sources"))).collect();
    findings.extend(report.refused.iter().map(|(path, why)| finding(path, 1, format!("the order cannot be read: {why}"))));
    let mut summary = String::new();
    // Writing to a `String` cannot fail.
    let _ = writeln!(
        summary,
        "order: {} of {} logic files and {} of {} test files have items out of order; after the fixer {} files keep {} items",
        report.logic.files_out, report.logic.files, report.tests.files_out, report.tests.files, report.kept_files, report.kept_items
    );
    Ok((findings, summary))
}

/// Every finding of the layout checks in `repo` at `root`, and the totals in words.
pub(crate) fn gather(root: &Path, repo: &Repo, fewest_files: usize) -> Result<(Vec<Finding>, String), String> {
    let code = testcode::check(repo);
    let (mut objects_found, spread) = objects::check(repo);
    let (order_found, order_summary) = order(root, repo, fewest_files)?;
    let mut findings = mirror::check(repo);
    findings.extend(declarations::check(repo));
    findings.extend(integration::check(root, repo));
    findings.extend(code.findings.iter().cloned());
    let mod_rs = repo.sources.keys().filter(|path| path.rsplit('/').next() == Some("mod.rs"));
    findings.extend(mod_rs.map(|path| Finding {
        check: Check::ModRs,
        path: path.clone(),
        count: 1,
        what: "is named `mod.rs`: write the file beside the folder of its modules".to_owned(),
    }));
    findings.extend(seeds::check(repo));
    findings.append(&mut objects_found);
    findings.extend(order_found);
    let many = spread.two + spread.three_to_five + spread.six_or_more;
    let mut summary = String::new();
    let _ = writeln!(
        summary,
        "objects: {many} handwritten logic files hold two or more (2: {}, 3 to 5: {}, 6 or more: {}); one: {}; none: {}",
        spread.two, spread.three_to_five, spread.six_or_more, spread.one, spread.none
    );
    summary.push_str(&order_summary);
    Ok((findings, summary))
}

/// `cargo xtask layout [--root DIR] [--deny | --shrink]` in the repository at `root`. A term of a filter of nextest that matches no test fails `--deny` and is in no list.
pub(crate) fn run(root: &Path, args: &[&str], usage: &str) -> Result<(), String> {
    let (root, mode) = request(root, args, usage)?;
    let repo = Repo::load(&root, FEWEST_FILES, FEWEST_CRATES)?;
    let (findings, summary) = gather(&root, &repo, FEWEST_FILES)?;
    println!("layout: {} Rust files in {} crates\n", repo.sources.len(), repo.crates.len());
    if mode != Mode::Shrink {
        println!("{summary}");
    }
    let unmatched = nextest::check(&root, &repo)?;
    for line in &unmatched {
        println!("{line}");
    }
    conclude(&root, &Check::LAYOUT, &findings, mode, "layout")?;
    nextest::refusal(mode, &unmatched)
}

#[cfg(test)]
#[path = "../../../unit-tests/xtask/src/layout/checks/tests.rs"]
mod tests;
