//! What a run over the pages found: errors for the pages held to the rules, and warnings by page and kind for the pages held back.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use super::kind::Kind;
use super::rules::{Finding, Rule};

/// Most errors named for one page; the rest are counted.
const MAX_ERRORS_PER_PAGE: usize = 200;

/// The findings of one page.
#[derive(Debug, Clone)]
pub struct PageReport {
    pub path: String,
    pub kind: Kind,
    pub findings: Vec<Finding>,
    /// A row of the list covers the page, so a finding in it only warns.
    pub held_back: bool,
    /// How many generated blocks the check skipped in it.
    pub generated: usize,
    /// How many units it read outside them.
    pub units: usize,
}

/// The findings of a run.
#[derive(Debug, Clone, Default)]
pub struct Report {
    pub pages: Vec<PageReport>,
    /// What is wrong with the run itself, such as a row of the list that covers no page.
    pub problems: Vec<String>,
}

impl Report {
    /// `file:line: rule: detail` for each finding that fails the check, after the problems of the run. A page that cannot be read,
    /// or whose generated block has no end, fails it whether or not it is held back.
    pub fn errors(&self) -> Vec<String> {
        let mut out = self.problems.clone();
        for page in &self.pages {
            let mut failing = page.findings.iter().filter(|f| !page.held_back || f.rule.fails_every_page());
            out.extend(failing.by_ref().take(MAX_ERRORS_PER_PAGE).map(|f| line_of(&page.path, f)));
            let more = failing.count();
            if more > 0 {
                out.push(format!("{}: and {more} more", page.path));
            }
        }
        out
    }

    /// The warnings: the findings of each page that is held back, most first, and the totals of each kind of page.
    pub fn warnings(&self) -> String {
        let mut warned: Vec<&PageReport> = self.pages.iter().filter(|p| p.held_back && !p.findings.is_empty()).collect();
        warned.sort_by(|a, b| b.findings.len().cmp(&a.findings.len()).then_with(|| a.path.cmp(&b.path)));
        let mut out = String::from("docs style: warnings by page (most first)\n");
        for page in warned {
            let counts = count(&page.findings);
            let parts: Vec<String> = counts.iter().map(|(rule, n)| format!("{} {n}", rule.label())).collect();
            let _ = writeln!(out, "  {} [{}]: {} ({})", page.path, page.kind.label(), page.findings.len(), parts.join(", "));
        }
        out.push_str(&self.totals());
        out
    }

    /// One line per kind: its pages, those with findings, and the findings of each rule.
    pub fn totals(&self) -> String {
        let mut out = String::from("docs style: totals by kind (pages, pages with findings, findings by rule)\n");
        for kind in Kind::ALL {
            let pages: Vec<&PageReport> = self.pages.iter().filter(|p| p.kind == kind).collect();
            if pages.is_empty() {
                continue;
            }
            let with = pages.iter().filter(|p| !p.findings.is_empty()).count();
            let all: Vec<Finding> = pages.iter().flat_map(|p| p.findings.iter().cloned()).collect();
            let parts: Vec<String> = count(&all).iter().map(|(rule, n)| format!("{} {n}", rule.label())).collect();
            let _ = writeln!(out, "  {}: {} pages, {with} with findings: {}", kind.label(), pages.len(), parts.join(", "));
        }
        out
    }
}

/// The findings of each rule, in the order of the rules.
fn count(findings: &[Finding]) -> BTreeMap<Rule, usize> {
    let mut counts = BTreeMap::new();
    for finding in findings {
        *counts.entry(finding.rule).or_insert(0) += 1;
    }
    counts
}

fn line_of(path: &str, finding: &Finding) -> String {
    format!("{path}:{}: {}: {}", finding.line, finding.rule.label(), finding.detail)
}
