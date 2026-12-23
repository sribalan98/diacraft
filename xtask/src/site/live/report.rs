//! The findings of a deploy check, by file, and the counts of failures and warnings.

use super::{Entry, Level};

#[derive(Debug, Clone, PartialEq, Eq)]
pub(in crate::site) struct Report {
    pub(in crate::site) entries: Vec<Entry>,
}

impl Report {
    /// The files with a failure.
    pub(in crate::site) fn failures(&self) -> usize {
        self.entries.iter().filter(|e| e.findings.iter().any(|f| f.level == Level::Fail)).count()
    }

    /// The files with a warning and no failure.
    pub(in crate::site) fn warnings(&self) -> usize {
        self.entries.iter().filter(|e| e.findings.iter().all(|f| f.level == Level::Warn) && !e.findings.is_empty()).count()
    }

    /// One line for each file, the findings under it, and the count.
    pub(in crate::site) fn lines(&self) -> Vec<String> {
        let mut lines = Vec::new();
        for entry in &self.entries {
            let level = match entry.findings.iter().map(|f| f.level).max() {
                Some(Level::Fail) => "FAIL",
                Some(Level::Warn) => "warn",
                None => "ok",
            };
            let conditional = entry.conditional.map_or("-".to_owned(), |status| status.to_string());
            lines.push(format!(
                "{level:<4} {} | {} | {} | {} | 304? {conditional} | {} bytes | {}",
                entry.status,
                entry.cache_control.as_deref().unwrap_or("-"),
                entry.encoding.as_deref().unwrap_or("-"),
                entry.etag.as_deref().unwrap_or("-"),
                entry.size,
                entry.redirect.as_deref().map_or_else(|| entry.path.clone(), |to| format!("{} -> {to}", entry.path))
            ));
            for finding in &entry.findings {
                lines.push(format!("       {}: {}", if finding.level == Level::Fail { "FAIL" } else { "warn" }, finding.text));
            }
        }
        lines.push(format!("deploy-check: {} URLs, {} failures, {} warnings", self.entries.len(), self.failures(), self.warnings()));
        lines
    }
}
