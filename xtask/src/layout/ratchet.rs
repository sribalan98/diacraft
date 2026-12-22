//! The findings of the checks against the lists of the ones that the tree may hold: a list gives a path, the most the check may find
//! there and the reason the path may stay, and it only shrinks.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write;
use std::path::Path;

use crate::layout::repo::crate_of;

/// The folder of the lists, from the root.
pub(crate) const FOLDER: &str = "xtask/src/layout/exceptions";

/// The most entries of one list that a report names.
const MOST_NAMED: usize = 100;

/// The most bytes of a list that is read.
const MOST_LIST_BYTES: u64 = 16 << 20;

/// What a check looks at.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Check {
    Mirror,
    Declarations,
    Integration,
    TestCode,
    ModRs,
    Seeds,
    Objects,
    Order,
    LogicSize,
    TestSize,
    FolderSize,
}

/// One thing a check found. A check that finds several at one path gives a finding each, and they add up.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Finding {
    pub(crate) check: Check,
    pub(crate) path: String,
    /// How many, or for a size check the size.
    pub(crate) count: usize,
    pub(crate) what: String,
}

/// One row of a list: the most the check may find at the path, and the reason the path may stay. A row with no reason is one that `--deny`
/// fails on; `--shrink` never gives one a reason.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Entry {
    pub(crate) count: usize,
    pub(crate) reason: Option<String>,
}

/// A finding that no list holds, or that is more than its list allows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct New {
    pub(crate) check: Check,
    pub(crate) path: String,
    pub(crate) found: usize,
    pub(crate) listed: Option<usize>,
    pub(crate) what: String,
}

/// An entry of a list that is more than what the check found: it can be lowered. One with nothing found can be deleted, and `--deny`
/// fails on it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Stale {
    pub(crate) check: Check,
    pub(crate) path: String,
    pub(crate) listed: usize,
    pub(crate) found: usize,
}

/// A finding that its list holds, with the reason of the row that holds it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Held {
    pub(crate) check: Check,
    pub(crate) path: String,
    pub(crate) found: usize,
    pub(crate) listed: usize,
    pub(crate) reason: Option<String>,
}

/// A row of a list that has no reason.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Bare {
    pub(crate) check: Check,
    pub(crate) path: String,
}

/// The totals of one check.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Row {
    /// The paths with findings, and the findings.
    pub(crate) paths: usize,
    pub(crate) found: usize,
    pub(crate) listed: usize,
    pub(crate) new: usize,
    pub(crate) stale: usize,
}

/// The findings judged against the lists.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Verdict {
    pub(crate) rows: BTreeMap<Check, Row>,
    pub(crate) new: Vec<New>,
    pub(crate) stale: Vec<Stale>,
    pub(crate) held: Vec<Held>,
    pub(crate) bare: Vec<Bare>,
}

impl Check {
    pub(crate) const LAYOUT: [Check; 8] =
        [Check::Mirror, Check::Declarations, Check::Integration, Check::TestCode, Check::ModRs, Check::Seeds, Check::Objects, Check::Order];
    pub(crate) const SIZES: [Check; 3] = [Check::LogicSize, Check::TestSize, Check::FolderSize];

    pub(crate) fn name(self) -> &'static str {
        match self {
            Check::Mirror => "mirror",
            Check::Declarations => "declarations",
            Check::Integration => "integration",
            Check::TestCode => "test-code",
            Check::ModRs => "mod-rs",
            Check::Seeds => "seeds",
            Check::Objects => "objects",
            Check::Order => "order",
            Check::LogicSize => "size-logic",
            Check::TestSize => "size-test",
            Check::FolderSize => "size-folder",
        }
    }

    /// Whether the count is a size (lines or files) and not a number of findings.
    pub(crate) fn measures(self) -> bool {
        Check::SIZES.contains(&self)
    }

    /// The command that runs the check.
    fn command(self) -> &'static str {
        if self.measures() { "sizes" } else { "layout" }
    }

    /// The list of the check, from the root.
    pub(crate) fn list(self) -> String {
        format!("{FOLDER}/{}.tsv", self.name())
    }
}

/// What each check found at each path.
fn merged(findings: &[Finding]) -> BTreeMap<(Check, &str), (usize, Vec<&str>)> {
    let mut found: BTreeMap<(Check, &str), (usize, Vec<&str>)> = BTreeMap::new();
    for finding in findings {
        let entry = found.entry((finding.check, finding.path.as_str())).or_default();
        entry.0 = entry.0.saturating_add(finding.count);
        entry.1.push(&finding.what);
    }
    found
}

/// The path, the count and the reason of a row, or what is wrong with it. A reason that is empty or blank is no reason.
fn parse_row(row: &str) -> Result<(&str, Entry), &'static str> {
    const NOT_A_ROW: &str = "not a path, a tab and a number, and then a tab and the reason";
    let (path, rest) = row.split_once('\t').ok_or(NOT_A_ROW)?;
    let (count, reason) = rest.split_once('\t').map_or((rest, None), |(count, reason)| (count, Some(reason)));
    let count = count.parse::<usize>().map_err(|_| NOT_A_ROW)?;
    if reason.is_some_and(|reason| reason.contains('\t')) {
        return Err("the reason holds a tab");
    }
    let reason = reason.map(str::trim).filter(|reason| !reason.is_empty()).map(str::to_owned);
    Ok((path, Entry { count, reason }))
}

/// The entries of the list of `check` under `root`, `None` when there is no list.
fn read_list(root: &Path, check: Check) -> Result<Option<BTreeMap<String, Entry>>, String> {
    let name = check.list();
    let file = root.join(&name);
    match std::fs::metadata(&file) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(format!("{name}: cannot read: {e}")),
        Ok(meta) if meta.len() > MOST_LIST_BYTES => return Err(format!("{name}: is larger than the lists the check reads")),
        Ok(_) => {}
    }
    let text = std::fs::read_to_string(&file).map_err(|e| format!("{name}: cannot read: {e}"))?;
    let mut entries = BTreeMap::new();
    for (line, row) in text.lines().enumerate().filter(|(_, l)| !l.is_empty() && !l.starts_with('#')) {
        let (path, entry) = parse_row(row).map_err(|why| format!("{name}: line {}: {why}: {row}", line + 1))?;
        if entries.insert(path.to_owned(), entry).is_some() {
            return Err(format!("{name}: line {}: {path} is listed twice", line + 1));
        }
    }
    Ok(Some(entries))
}

/// The findings of `checks` against their lists under `root`.
pub(crate) fn judge(root: &Path, checks: &[Check], findings: &[Finding]) -> Result<Verdict, String> {
    let found = merged(findings);
    let mut verdict = Verdict::default();
    for &check in checks {
        let list = read_list(root, check)?.unwrap_or_default();
        let row = verdict.rows.entry(check).or_default();
        row.listed = list.len();
        for (&(_, path), (count, what)) in found.range((check, "")..).take_while(|((c, _), _)| *c == check) {
            row.paths += 1;
            row.found = row.found.saturating_add(*count);
            let entry = list.get(path);
            match entry {
                Some(entry) if *count <= entry.count => {
                    let reason = entry.reason.clone();
                    verdict.held.push(Held { check, path: path.to_owned(), found: *count, listed: entry.count, reason });
                }
                _ => {
                    row.new += 1;
                    let listed = entry.map(|entry| entry.count);
                    verdict.new.push(New { check, path: path.to_owned(), found: *count, listed, what: what.join("; ") });
                }
            }
        }
        for (path, entry) in &list {
            let now = found.get(&(check, path.as_str())).map_or(0, |(count, _)| *count);
            if now < entry.count || now == 0 {
                row.stale += 1;
                verdict.stale.push(Stale { check, path: path.clone(), listed: entry.count, found: now });
            }
            if entry.reason.is_none() {
                verdict.bare.push(Bare { check, path: path.clone() });
            }
        }
    }
    Ok(verdict)
}

/// The text of the list of `check` with `entries`. A row with no reason is written as a path, a tab and a count: never with an empty
/// third column.
fn list_text(check: Check, entries: &BTreeMap<String, Entry>) -> String {
    let unit = match check {
        Check::LogicSize | Check::TestSize => "the most lines the file may have",
        Check::FolderSize => "the most .rs files the folder may hold",
        _ => "the most findings at the path",
    };
    let mut text = format!(
        "# The findings of `cargo xtask {}` (check `{}`) that the tree may still hold: a path, a tab, {unit}, a tab and the reason it may stay.\n\
         # The list only shrinks: `cargo xtask {} --shrink` drops or lowers the entries that no longer apply and keeps their reasons.\n\
         # `cargo xtask {} --deny` fails on a row with no reason.\n",
        check.command(),
        check.name(),
        check.command(),
        check.command()
    );
    for (path, Entry { count, reason }) in entries {
        // Writing to a `String` cannot fail.
        let _ = match reason {
            Some(reason) => writeln!(text, "{path}\t{count}\t{reason}"),
            None => writeln!(text, "{path}\t{count}"),
        };
    }
    text
}

/// Lowers or drops the entries of the lists of `checks` that no longer apply, keeping their reasons, and writes a list that is not there yet
/// from what was found, its rows with no reason. It never adds to a list that is there, nor raises an entry, nor gives a reason. Returns
/// the lists it wrote.
pub(crate) fn shrink(root: &Path, checks: &[Check], findings: &[Finding]) -> Result<Vec<String>, String> {
    let found = merged(findings);
    let mut written = Vec::new();
    for &check in checks {
        let old = read_list(root, check)?;
        let now = found.range((check, "")..).take_while(|((c, _), _)| *c == check).map(|((_, path), (count, _))| (path, *count));
        let entries: BTreeMap<String, Entry> = match &old {
            None => now.map(|(path, count)| ((*path).to_owned(), Entry { count, reason: None })).collect(),
            Some(old) => now
                .filter_map(|(path, count)| {
                    let listed = old.get(*path)?;
                    Some(((*path).to_owned(), Entry { count: count.min(listed.count), reason: listed.reason.clone() }))
                })
                .collect(),
        };
        if old.as_ref() == Some(&entries) {
            continue;
        }
        let name = check.list();
        let file = root.join(&name);
        if let Some(folder) = file.parent() {
            std::fs::create_dir_all(folder).map_err(|e| format!("{name}: cannot make its folder: {e}"))?;
        }
        std::fs::write(&file, list_text(check, &entries)).map_err(|e| format!("{name}: cannot write: {e}"))?;
        written.push(name);
    }
    Ok(written)
}

/// Appends up to `most` of `lines` under `title`.
fn name_some(out: &mut String, title: &str, lines: Vec<String>, most: usize) {
    if lines.is_empty() {
        return;
    }
    let _ = writeln!(out, "{title} ({}):", lines.len());
    let rest = lines.len().saturating_sub(most);
    for line in lines.into_iter().take(most) {
        let _ = writeln!(out, "  {line}");
    }
    if rest > 0 {
        let _ = writeln!(out, "  and {rest} more");
    }
}

/// The report's tables of totals, its lists of new and stale entries and of the rows with no reason, and each finding that a row holds
/// with the reason of the row.
pub(crate) fn render(verdict: &Verdict, findings: &[Finding]) -> String {
    let mut out = format!("{:<14} {:>7} {:>9} {:>8} {:>6} {:>6}\n", "check", "paths", "findings", "in list", "new", "stale");
    for (check, row) in &verdict.rows {
        let found = if check.measures() { "-".to_owned() } else { row.found.to_string() };
        let _ = writeln!(out, "{:<14} {:>7} {found:>9} {:>8} {:>6} {:>6}", check.name(), row.paths, row.listed, row.new, row.stale);
    }
    let paths: BTreeSet<(Check, &str)> = findings.iter().map(|f| (f.check, f.path.as_str())).collect();
    let mut crates: BTreeMap<&str, BTreeMap<Check, usize>> = BTreeMap::new();
    for (check, path) in paths {
        *crates.entry(crate_of(path).unwrap_or("(other)")).or_default().entry(check).or_default() += 1;
    }
    let _ = write!(out, "\npaths with findings, by crate:\n{:<26}", "crate");
    for check in verdict.rows.keys() {
        let _ = write!(out, " {:>12}", check.name());
    }
    out.push('\n');
    for (name, counts) in &crates {
        let _ = write!(out, "{name:<26}");
        for check in verdict.rows.keys() {
            let _ = write!(out, " {:>12}", counts.get(check).copied().unwrap_or(0));
        }
        out.push('\n');
    }
    let new = verdict.new.iter().map(|n| {
        let listed = n.listed.map_or_else(String::new, |listed| format!(" (listed {listed}, now {})", n.found));
        format!("{} {}{listed}: {}", n.check.name(), n.path, n.what)
    });
    name_some(&mut out, "not in the lists", new.collect(), MOST_NAMED);
    let stale = verdict.stale.iter().map(|s| format!("{} {}: listed {}, found {}", s.check.name(), s.path, s.listed, s.found));
    name_some(&mut out, "stale entries of the lists, to delete or lower", stale.collect(), MOST_NAMED);
    let bare = verdict.bare.iter().map(|b| format!("{} {}", b.check.name(), b.path));
    name_some(&mut out, "entries of the lists with no reason", bare.collect(), MOST_NAMED);
    let held = verdict.held.iter().map(|h| {
        let reason = h.reason.as_deref().unwrap_or("no reason");
        format!("{} {}: found {}, listed {}: {reason}", h.check.name(), h.path, h.found, h.listed)
    });
    name_some(&mut out, "held by the lists, with their reasons", held.collect(), usize::MAX);
    out
}

#[cfg(test)]
#[path = "../../../unit-tests/xtask/src/layout/ratchet/tests.rs"]
mod tests;
