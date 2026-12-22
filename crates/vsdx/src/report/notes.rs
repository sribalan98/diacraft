//! The collector that fills the lists of a report, each bounded.

use super::ReadReport;

/// The collector that fills the lists of a report, each bounded.
pub(crate) struct Notes {
    pub report: ReadReport,
    cap: usize,
}

impl Notes {
    pub(crate) fn new(cap: usize) -> Notes {
        Notes { report: ReadReport::default(), cap }
    }

    /// A warning: counted always, worded while the list has room. `message` is built only when it is kept.
    pub(crate) fn warn(&mut self, class: &'static str, message: impl FnOnce() -> String) {
        let n = self.report.warning_counts.entry(class).or_insert(0);
        *n = n.saturating_add(1);
        if self.report.warnings.len() < self.cap {
            self.report.warnings.push(message());
        }
    }
}

/// What the sheet codec says goes in the report like everything else the reader says: the warnings in one list, in the order they were made.
impl diacraft_sheetxml::Diagnostics for Notes {
    fn warn(&mut self, class: &'static str, message: impl FnOnce() -> String) {
        Notes::warn(self, class, message);
    }

    fn formula_error(&mut self, class: &'static str) {
        let n = self.report.formula_errors.entry(class).or_insert(0);
        *n = n.saturating_add(1);
    }
}
