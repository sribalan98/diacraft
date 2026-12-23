//! The check of the docs style guide: every Markdown page against the limits and rules of its kind.
//!
//! A finding fails the check, except in a page that `held-back.txt` lists, where it only warns.

pub mod held_back;
pub mod kind;
pub mod report;
pub mod rules;

mod blocks;
mod ids;
mod inline;
mod sentence;

use std::collections::BTreeSet;
use std::io::Read as _;
use std::path::Path;

use crate::pages::parity;
use held_back::HeldBack;
use report::{PageReport, Report};
use rules::{Finding, Rule};

/// The list of the pages whose findings only warn, from the root.
pub const HELD_BACK_LIST: &str = "xtask/src/pages/docs_check/held-back.txt";
/// The largest page that is read.
const MAX_PAGE_BYTES: u64 = 16 * 1024 * 1024;
/// The fewest pages, help topics and pages of `docs/` that a run of the tree must see: a run that reads less has checked less.
const MIN_PAGES: usize = 150;
const MIN_HELP_TOPICS: usize = 100;
const MIN_DOCS_PAGES: usize = 20;
/// The fewest pages whose generated blocks a run of the tree must skip: the command pages, their index and the stencil list.
const MIN_GENERATED_PAGES: usize = 19;
/// The fewest feature names a run must read from the parity checklist, which holds 978.
const MIN_FEATURE_NAMES: usize = 900;

/// Checks every Markdown page under `root`, prints the warnings and fails on an error.
pub fn run(root: &Path) -> Result<(), String> {
    let pages = markdown_pages(root)?;
    let held_back = held_back_list(root)?;
    let mut report = check_pages(root, &pages, &held_back);
    report.problems.extend(floor_problems(&pages));
    let generated = generated_problems(&report);
    report.problems.extend(generated);
    print!("{}", report.warnings());
    let errors = report.errors();
    if errors.is_empty() {
        let held = report.pages.iter().filter(|p| p.held_back).count();
        println!("docs style: ok ({} pages, {held} held back)", pages.len());
        return Ok(());
    }
    Err(format!("docs style: errors:\n  {}", errors.join("\n  ")))
}

/// The Markdown files git knows under `root`, tracked or not ignored.
pub fn markdown_pages(root: &Path) -> Result<Vec<String>, String> {
    let files = crate::repo_files(root)?;
    Ok(files.into_iter().filter(|f| Path::new(f).extension().is_some_and(|x| x.eq_ignore_ascii_case("md"))).collect())
}

/// What is wrong when the pages are fewer than the tree has.
pub fn floor_problems(pages: &[String]) -> Vec<String> {
    let help = pages.iter().filter(|p| p.starts_with("help/topics/")).count();
    let docs = pages.iter().filter(|p| p.strip_prefix("docs/").is_some_and(|rest| !rest.contains('/'))).count();
    [("Markdown pages", pages.len(), MIN_PAGES), ("help topics", help, MIN_HELP_TOPICS), ("pages in docs/", docs, MIN_DOCS_PAGES)]
        .into_iter()
        .filter(|&(_, seen, floor)| seen < floor)
        .map(|(what, seen, floor)| format!("the style check saw {seen} {what}, fewer than the {floor} the tree holds"))
        .collect()
}

/// What is wrong when the check skips generated blocks on fewer pages than the tree holds, or reads nothing of a page
/// outside its generated blocks.
pub fn generated_problems(report: &Report) -> Vec<String> {
    let pages: Vec<&PageReport> = report.pages.iter().filter(|p| p.generated > 0).collect();
    let mut out = Vec::new();
    if pages.len() < MIN_GENERATED_PAGES {
        out.push(format!("the style check skipped generated blocks on {} pages, fewer than the {MIN_GENERATED_PAGES} the tree holds", pages.len()));
    }
    let unread = pages.iter().filter(|p| p.units == 0);
    out.extend(unread.map(|p| format!("{}: the style check read nothing outside its generated blocks", p.path)));
    out
}

/// The rows of [`HELD_BACK_LIST`]; every line of it that is no row is named.
pub fn held_back_list(root: &Path) -> Result<Vec<HeldBack>, String> {
    let text = read_page(&root.join(HELD_BACK_LIST)).map_err(|why| format!("{HELD_BACK_LIST}: {why}"))?;
    held_back::rows(&text).map_err(|bad| bad.iter().map(|why| format!("{HELD_BACK_LIST}: {why}")).collect::<Vec<_>>().join("\n  "))
}

/// The findings of `pages` (paths from `root`), each held to the rules unless a row of `held_back` covers it.
pub fn check_pages(root: &Path, pages: &[String], held_back: &[HeldBack]) -> Report {
    let mut report = Report::default();
    let names = feature_names(root, pages).unwrap_or_else(|why| {
        report.problems.push(why);
        BTreeSet::new()
    });
    for path in pages {
        let checked = match read_page(&root.join(path)) {
            Ok(text) => rules::check_page(path, &text, &names),
            Err(why) => rules::Checked { findings: vec![Finding { line: 0, rule: Rule::Unreadable, detail: why }], ..Default::default() },
        };
        let kind = kind::kind_of(path);
        let rules::Checked { findings, generated, units } = checked;
        let held = held_back.iter().any(|row| row.covers(path));
        report.pages.push(PageReport { path: path.clone(), kind, findings, held_back: held, generated, units });
    }
    let problems = row_problems(held_back, &report.pages);
    report.problems.extend(problems);
    report
}

/// What is wrong with the rows: a row that covers no page of the tree, and a row with no finding left to hold back, so that
/// the list only shrinks.
fn row_problems(held_back: &[HeldBack], pages: &[PageReport]) -> Vec<String> {
    let mut problems = Vec::new();
    for row in held_back {
        let path = &row.path;
        let mut covered = pages.iter().filter(|p| row.covers(&p.path)).peekable();
        if covered.peek().is_none() {
            let what = if path.ends_with('/') { "holds no Markdown page" } else { "is no Markdown page" };
            problems.push(format!("{HELD_BACK_LIST}: `{path}` {what} of this tree"));
        } else if covered.all(|p| p.findings.is_empty()) {
            problems.push(format!("{HELD_BACK_LIST}: `{path}` has no finding left, so take its row out"));
        }
    }
    problems
}

/// The feature names of the parity checklist, as a reader sees them: none when `pages` has no checklist.
fn feature_names(root: &Path, pages: &[String]) -> Result<BTreeSet<String>, String> {
    let checklist = crate::pages::parity::CHECKLIST;
    if !pages.iter().any(|page| page == checklist) {
        return Ok(BTreeSet::new());
    }
    let text = read_page(&root.join(checklist)).map_err(|why| format!("{checklist}: {why}"))?;
    let names: BTreeSet<String> = parity::checklist_rows(&text)?.into_iter().map(|(_, feature, _, _)| inline::clean(&feature)).collect();
    if names.len() < MIN_FEATURE_NAMES {
        return Err(format!(
            "{checklist}: the style check read {} feature names, fewer than the {MIN_FEATURE_NAMES} the checklist holds",
            names.len()
        ));
    }
    Ok(names)
}

fn read_page(path: &Path) -> Result<String, String> {
    let file = std::fs::File::open(path).map_err(|e| format!("cannot read: {e}"))?;
    let mut text = String::new();
    file.take(MAX_PAGE_BYTES + 1).read_to_string(&mut text).map_err(|e| format!("cannot read: {e}"))?;
    if text.len() as u64 > MAX_PAGE_BYTES {
        return Err(format!("larger than {MAX_PAGE_BYTES} bytes"));
    }
    Ok(text)
}
