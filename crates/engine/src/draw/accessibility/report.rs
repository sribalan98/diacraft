//! What a check found.

use super::{Cut, Finding, Rule, Severity};

/// What a check found.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Report {
    pub findings: Vec<Finding>,
    pub pages_checked: usize,
    /// Top-level shapes looked at by the rules.
    pub shapes_checked: usize,
    /// Top-level shapes the scope leaves out (connectors, guides, shapes on hidden layers, shapes deleted from a master).
    pub shapes_skipped: usize,
    pub cut: Option<Cut>,
    /// What the check left out and why, for a page it was asked for and does not check.
    pub notes: Vec<String>,
}

impl Report {
    /// How many findings of a severity the list holds.
    pub fn count(&self, severity: Severity) -> usize {
        self.findings.iter().filter(|f| f.rule.severity() == severity).count()
    }

    /// How many findings of a rule the list holds.
    pub(crate) fn count_rule(&self, rule: Rule) -> usize {
        self.findings.iter().filter(|f| f.rule == rule).count()
    }
}
