//! The sections.

use std::collections::HashSet;

use crate::inline::valid_id;
use crate::{Code, MAX_TIPS_ROWS, Problem, report};

use super::{rows, unescape};

/// A section of the help home.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Section {
    /// Its title.
    pub title: String,
    /// Its topics, in order.
    pub topics: Vec<String>,
    /// The line of each topic's row.
    pub lines: Vec<usize>,
}

/// The sections.
#[derive(Clone, Debug, Default)]
pub struct Sections {
    sections: Vec<Section>,
}

impl Sections {
    /// Reads `sections.tsv`, skipping the rows that break a rule.
    pub fn parse(text: &str) -> (Sections, Vec<Problem>) {
        let mut problems = Vec::new();
        let mut out = Sections::default();
        let mut seen = HashSet::new();
        for (n, columns) in rows(text, MAX_TIPS_ROWS, &mut problems) {
            let [title, topic] = columns.as_slice() else {
                report(&mut problems, n, Code::RowColumns, &format!("{} columns", columns.len()));
                continue;
            };
            let Some(title) = unescape(title).map(|t| t.trim().to_owned()).filter(|t| !t.is_empty()) else {
                report(&mut problems, n, Code::RowKey, "");
                continue;
            };
            if !valid_id(topic) {
                report(&mut problems, n, Code::TargetId, topic);
                continue;
            }
            if !seen.insert((title.clone(), (*topic).to_owned())) {
                report(&mut problems, n, Code::RowDuplicate, topic);
                continue;
            }
            match out.sections.iter_mut().find(|s| s.title == title) {
                Some(section) => {
                    section.topics.push((*topic).to_owned());
                    section.lines.push(n);
                }
                None => out.sections.push(Section { title, topics: vec![(*topic).to_owned()], lines: vec![n] }),
            }
        }
        problems.sort_by_key(|p| p.line);
        (out, problems)
    }

    /// The sections, in the order they first appear.
    pub fn sections(&self) -> &[Section] {
        &self.sections
    }
}
