//! The sheets of a print.

use super::{PagePlan, Sheet};

/// The sheets of a print.
#[derive(Clone, Debug, PartialEq)]
pub struct JobPlan {
    pub pages: Vec<PagePlan>,
}

/// A run of sheets that take the same paper: what one print job to a printer holds, since a printer takes one paper and a driver one
/// orientation to a job.
#[derive(Clone, Debug, PartialEq)]
pub struct Run {
    /// The sheets' numbers: `first..first + count`.
    pub first: usize,
    pub count: usize,
    /// The sheet in inches, the shorter side first (a sheet turned is the same paper).
    pub paper: (f64, f64),
}

impl JobPlan {
    /// How many sheets the print takes.
    pub fn sheet_count(&self) -> usize {
        self.pages.iter().map(|p| p.sheets.len()).sum()
    }

    /// Every sheet, in print order.
    pub fn sheets(&self) -> impl Iterator<Item = (&PagePlan, &Sheet)> {
        self.pages.iter().flat_map(|p| p.sheets.iter().map(move |s| (p, s)))
    }

    /// The `n`th sheet of the print (from 0) and the plan of its page.
    pub fn sheet(&self, n: usize) -> Option<(&PagePlan, &Sheet)> {
        self.sheets().nth(n)
    }

    /// The runs of consecutive sheets that take the same paper, whichever way round. Papers are told apart to a hundredth of an inch.
    pub fn runs(&self) -> Vec<Run> {
        let key = |s: &Sheet| {
            let (a, b) = if s.width <= s.height { (s.width, s.height) } else { (s.height, s.width) };
            ((a * 100.0).round() as i64, (b * 100.0).round() as i64, (a, b))
        };
        let mut runs: Vec<(Run, (i64, i64))> = Vec::new();
        for (n, (_, sheet)) in self.sheets().enumerate() {
            let (ka, kb, paper) = key(sheet);
            match runs.last_mut() {
                Some((run, k)) if *k == (ka, kb) => run.count += 1,
                _ => runs.push((Run { first: n, count: 1, paper }, (ka, kb))),
            }
        }
        runs.into_iter().map(|(run, _)| run).collect()
    }
}
