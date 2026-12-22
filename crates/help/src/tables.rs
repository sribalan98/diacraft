//! The three tables of a help tree: tips, the help map and the sections.
//!
//! All three are tab-separated, one row a line, with `#` lines and blank lines skipped and `\n`, `\t` and `\\` the only escapes. A row that breaks a rule is skipped and
//! reported with its line (a checker fails on any problem, the program skips the row and goes on), the first of two rows with one key is kept, and no table holds more rows
//! than its cap.
//!
//! * **tips** (`tips.tsv`): `key`, `description`, `keywords`. The key is the id of a ribbon control or of a command; the description is at most 400 characters; the keywords are
//!   words separated by spaces, at most 32.
//! * **map** (`map.tsv`): `place`, `target`, `note`. See [`Place`]. The target is a topic id, a topic id and `#anchor`, or `none` with a note that says why.
//! * **sections** (`sections.tsv`): `section`, `topic`. The sections of the help home in the order they first appear, each with its topics in the order of their rows.

mod map;
mod place;
mod sections;
mod tips;

pub use map::{Map, MapRow, MapTarget};
pub use place::Place;
pub use sections::{Section, Sections};
pub use tips::{Tip, Tips};

use crate::{Code, MAX_ROW_BYTES, Problem, report};

/// The columns of a row, split at tabs.
pub fn split_tsv_row(line: &str) -> Vec<&str> {
    line.split('\t').collect()
}

/// A column with `\n`, `\t` and `\\` read; `None` for a backslash before anything else, or at the end.
pub fn unescape(text: &str) -> Option<String> {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('n') => out.push('\n'),
            Some('t') => out.push('\t'),
            Some('\\') => out.push('\\'),
            _ => return None,
        }
    }
    Some(out)
}

/// The rows of a table: line number and columns. A row over the byte cap or with a control character is reported and left out, and so is every row past `cap`.
fn rows<'a>(text: &'a str, cap: usize, problems: &mut Vec<Problem>) -> Vec<(usize, Vec<&'a str>)> {
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    let mut out = Vec::new();
    let mut count = 0usize;
    for (i, line) in text.lines().enumerate() {
        let n = i + 1;
        if line.trim().is_empty() || line.starts_with('#') {
            continue;
        }
        if line.len() > MAX_ROW_BYTES {
            report(problems, n, Code::RowTooLong, "");
            continue;
        }
        if line.chars().any(|c| c.is_control() && c != '\t') {
            report(problems, n, Code::RowControl, "");
            continue;
        }
        if count >= cap {
            report(problems, n, Code::TooManyRows, "");
            break;
        }
        count += 1;
        out.push((n, split_tsv_row(line)));
    }
    out
}

// ------------------------------------------------------------------------------------------------ sections
