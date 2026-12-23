//! A rule a text breaks: which one, where, and what the text said there.

use std::fmt;

use crate::Code;

/// The most problems one read keeps: a hostile file can have a problem on every line, and the rest are not recorded.
pub const MAX_PROBLEMS: usize = 100;

/// A rule a text breaks: which one, where, and what the text said there. `line` counts from 1 (0 is the file as a whole).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Problem {
    /// The line of the file, from 1; 0 when the problem is the file's as a whole.
    pub line: usize,
    /// The rule.
    pub code: Code,
    /// What the text said, cut short, or empty. Never longer than 80 characters.
    pub detail: String,
}

impl Problem {
    /// A problem of `code` on `line`, with the text it was found at (cut to 80 characters).
    pub fn new(line: usize, code: Code, detail: &str) -> Problem {
        let detail: String = detail.chars().take(80).collect();
        Problem { line, code, detail }
    }
}

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.line > 0 {
            write!(f, "line {}: ", self.line)?;
        }
        f.write_str(self.code.words())?;
        if !self.detail.is_empty() {
            write!(f, " (`{}`)", self.detail)?;
        }
        Ok(())
    }
}

impl std::error::Error for Problem {}

/// Records a problem: not when the last one recorded is the same fault on the same line (a line that breaks one rule twice says it once), and no more than
/// [`MAX_PROBLEMS`].
pub(crate) fn report(problems: &mut Vec<Problem>, line: usize, code: Code, detail: &str) {
    if problems.len() >= MAX_PROBLEMS || problems.last().is_some_and(|p| p.line == line && p.code == code) {
        return;
    }
    problems.push(Problem::new(line, code, detail));
}
