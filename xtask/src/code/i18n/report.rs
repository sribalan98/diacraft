//! What each language's catalog lacks of the list of translated words, and what it holds that the list has not.
//!
//! `cargo xtask i18n report` prints it for every offered language. It informs and never fails: a test of `diacraft-i18n` is what keeps
//! the catalogs whole. A row is named by its context and its English text, as the list and a catalog write them.

use std::collections::BTreeSet;
use std::path::Path;

use super::extract::{Rows, escape};

/// One catalog against the list.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Share {
    /// The language's code.
    pub code: String,
    /// The rows of the list the catalog has.
    pub held: usize,
    /// The rows of the list it lacks, in the list's order.
    pub missing: Vec<Key>,
    /// The rows it holds that the list has not, in the catalog's order: an English text that was changed or taken out.
    pub stale: Vec<Key>,
    /// The rows the programs leave out, in the reader's words (`line N: …`).
    pub refused: Vec<String>,
}

/// A row's key as a file writes it: the context and the English text, with their escapes.
pub type Key = (String, String);

/// The keys of the list, as a file writes them.
pub fn listed(rows: &Rows) -> BTreeSet<Key> {
    rows.keys().map(|(context, english)| (escape(context), escape(english))).collect()
}

/// The keys of a catalog's rows, in its order: the first two columns of every line that is not blank and not a comment.
pub fn keys_of(catalog: &str) -> Vec<Key> {
    catalog
        .lines()
        .filter(|line| !line.trim().is_empty() && !line.starts_with('#'))
        .filter_map(|line| {
            let mut columns = line.trim_end_matches('\r').split('\t');
            Some((columns.next()?.to_owned(), columns.next()?.to_owned()))
        })
        .collect()
}

/// The catalog `text` of the language `code` against the `list`. `refused` are the reader's words for the rows it leaves out.
pub fn share(code: &str, list: &BTreeSet<Key>, text: &str, refused: Vec<String>) -> Share {
    let held: BTreeSet<Key> = keys_of(text).into_iter().collect();
    let missing: Vec<Key> = list.iter().filter(|key| !held.contains(*key)).cloned().collect();
    let mut seen = BTreeSet::new();
    let stale = keys_of(text).into_iter().filter(|key| !list.contains(key) && seen.insert(key.clone())).collect();
    Share { code: code.to_owned(), held: list.len() - missing.len(), missing, stale, refused }
}

/// The report as it is printed: a line for each language, then its rows.
pub fn text(shares: &[Share], listed: usize) -> String {
    let mut out = String::new();
    for share in shares {
        out.push_str(&format!(
            "{}: {} of {listed} rows; lacks {}; holds {} the list has not; {} left out by the reader\n",
            share.code,
            share.held,
            share.missing.len(),
            share.stale.len(),
            share.refused.len()
        ));
        for (context, english) in &share.missing {
            out.push_str(&format!("  lacks\t{}\t{english}\n", shown(context)));
        }
        for (context, english) in &share.stale {
            out.push_str(&format!("  not in the list\t{}\t{english}\n", shown(context)));
        }
        for problem in &share.refused {
            out.push_str(&format!("  left out\t{problem}\n"));
        }
    }
    out
}

/// A context as the report names it: `(none)` for the empty one, so that a line never starts its columns with a blank.
fn shown(context: &str) -> &str {
    if context.is_empty() { "(none)" } else { context }
}

/// The catalog of `code` under `root`, and what the reader says of it.
fn read(root: &Path, code: &str) -> Result<(String, Vec<String>), String> {
    let path = root.join(super::LOCALES).join(code).join(super::CATALOG);
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let refused = diacraft_i18n::Catalogs::from_owned(code, &text).problems();
    Ok((text, refused))
}

/// The shares of every offered language, by code.
pub fn shares(root: &Path, rows: &Rows) -> Result<Vec<Share>, String> {
    let list = listed(rows);
    let mut out = Vec::new();
    for (code, _) in diacraft_i18n::CATALOG_ASSETS {
        let (text, refused) = read(root, code)?;
        out.push(share(code, &list, &text, refused));
    }
    Ok(out)
}

#[cfg(test)]
#[path = "../../../../unit-tests/xtask/src/code/i18n/report/tests.rs"]
mod tests;
