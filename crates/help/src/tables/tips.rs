//! The tips table.

use std::collections::HashSet;

use crate::{Code, MAX_DESCRIPTION_CHARS, MAX_KEYWORDS, MAX_TIPS_ROWS, Problem, report};

use super::{rows, unescape};

/// A tip's row.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tip {
    /// The control or command id.
    pub key: String,
    /// The description.
    pub description: String,
    /// The search keywords.
    pub keywords: Vec<String>,
    /// The line of the row.
    pub line: usize,
}

/// The tips table.
#[derive(Clone, Debug, Default)]
pub struct Tips {
    rows: Vec<Tip>,
}

impl Tips {
    /// Reads `tips.tsv`, skipping the rows that break a rule.
    pub fn parse(text: &str) -> (Tips, Vec<Problem>) {
        let mut problems = Vec::new();
        let mut tips = Tips::default();
        let mut seen = HashSet::new();
        for (n, columns) in rows(text, MAX_TIPS_ROWS, &mut problems) {
            match tip(n, &columns) {
                Err((code, detail)) => report(&mut problems, n, code, &detail),
                Ok(row) if !seen.insert(row.key.clone()) => report(&mut problems, n, Code::RowDuplicate, &row.key),
                Ok(row) => tips.rows.push(row),
            }
        }
        problems.sort_by_key(|p| p.line);
        (tips, problems)
    }

    /// The row of `key`.
    pub fn get(&self, key: &str) -> Option<&Tip> {
        self.rows.iter().find(|r| r.key == key)
    }

    /// The rows, in order.
    pub fn rows(&self) -> &[Tip] {
        &self.rows
    }
}

fn tip(line: usize, columns: &[&str]) -> Result<Tip, (Code, String)> {
    let [key, description, keywords] = columns else { return Err((Code::RowColumns, format!("{} columns", columns.len()))) };
    if key.is_empty() || key.len() > 96 || !key.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'.') {
        return Err((Code::RowKey, (*key).to_owned()));
    }
    let (Some(description), Some(keywords)) = (unescape(description), unescape(keywords)) else { return Err((Code::RowEscape, String::new())) };
    let chars = description.chars().count();
    if chars == 0 || chars > MAX_DESCRIPTION_CHARS {
        return Err((Code::DescriptionLength, format!("{chars} characters")));
    }
    let words: Vec<String> = keywords.split_whitespace().map(str::to_owned).collect();
    if words.len() > MAX_KEYWORDS {
        return Err((Code::TooManyKeywords, format!("{} keywords", words.len())));
    }
    Ok(Tip { key: (*key).to_owned(), description, keywords: words, line })
}
