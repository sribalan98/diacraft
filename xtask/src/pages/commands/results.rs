//! The hand-written `Results` tables of a page, which name the commands by id.
//!
//! A table is a `Results` table when it stands under a heading whose text is `Results`, up to the next heading of the same or a higher level. Its first column holds
//! one id. Every id it names must be a command of the page, and it names each of them once.

use std::collections::BTreeSet;
use std::ops::Range;

/// The problems of the `Results` tables of `text` outside the generated block at `block`, each as `line: what`. A page with no `Results` table has none.
pub(super) fn problems(text: &str, block: Range<usize>, ids: &BTreeSet<String>) -> Vec<String> {
    let lines: Vec<(usize, &str)> = text
        .split_inclusive('\n')
        .scan(0usize, |at, line| {
            let start = *at;
            *at += line.len();
            Some((start, line.trim_end_matches('\n')))
        })
        .collect();
    let mut found = Vec::new();
    let mut named: BTreeSet<String> = BTreeSet::new();
    let (mut section, mut fenced, mut tabled) = (None, false, false);
    for (n, (start, line)) in lines.iter().enumerate() {
        if line.trim_start().starts_with("```") {
            fenced = !fenced;
        }
        if fenced || block.contains(start) {
            continue;
        }
        if let Some((level, title)) = heading(line) {
            if title.eq_ignore_ascii_case("results") {
                section = Some(level);
            } else if section.is_some_and(|open| level <= open) {
                section = None;
            }
            continue;
        }
        if section.is_none() || !line.starts_with('|') {
            continue;
        }
        tabled = true;
        if is_rule(line) || lines.get(n + 1).is_some_and(|(_, next)| is_rule(next)) {
            continue;
        }
        match first_cell_id(line) {
            Some(id) if !ids.contains(&id) => found.push(format!("{}: a `Results` table names `{id}`, which is no command of this page", n + 1)),
            Some(id) if !named.insert(id.clone()) => found.push(format!("{}: a `Results` table names `{id}` twice", n + 1)),
            Some(_) => {}
            None => found.push(format!("{}: a `Results` row does not start with one command id", n + 1)),
        }
    }
    if tabled {
        let missing: Vec<&str> = ids.difference(&named).map(String::as_str).collect();
        if !missing.is_empty() {
            found.push(format!(" the `Results` table leaves out: {}", missing.join(", ")));
        }
    }
    found
}

/// The level and text of an ATX heading.
fn heading(line: &str) -> Option<(usize, &str)> {
    let level = line.len() - line.trim_start_matches('#').len();
    let text = line.get(level..)?.strip_prefix(' ')?;
    (1..=6).contains(&level).then(|| (level, text.trim().trim_end_matches('#').trim()))
}

/// The separator row under a table's header.
fn is_rule(line: &str) -> bool {
    line.starts_with('|') && line.chars().all(|c| matches!(c, '|' | '-' | ':' | ' ')) && line.contains('-')
}

/// The id in the first cell of a table row, when the cell holds one id and nothing else (inline code or not).
pub(super) fn first_cell_id(line: &str) -> Option<String> {
    let cell = line.strip_prefix('|')?.split('|').next()?.trim();
    let id = cell.strip_prefix('`').and_then(|c| c.strip_suffix('`')).unwrap_or(cell);
    let fine = !id.is_empty() && id.contains('.') && id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'.');
    fine.then(|| id.to_owned())
}
