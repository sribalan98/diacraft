//! The entries of the scan's lists for a file that is gone: `cargo xtask brands` refuses them on this repository, since such an entry describes nothing,
//! and the text it allows would pass unseen in a later file of that path.

use super::{NAME_EXCEPTIONS, PRODUCT_USES, WRONG_DOMAIN_EXCEPTIONS, short};

/// The lists of the scan that name files.
pub const LISTS: [List<'static>; 3] =
    [("PRODUCT_USES", PRODUCT_USES), ("NAME_EXCEPTIONS", NAME_EXCEPTIONS), ("WRONG_DOMAIN_EXCEPTIONS", WRONG_DOMAIN_EXCEPTIONS)];

/// A file that only this repository has. The tree that `cargo xtask export-public` makes is without it, and without some of the files that the lists
/// name.
const PRIVATE_FILE: &str = "public/AGENTS.md";

/// A list of the scan, by its name, and its (file, text) entries.
pub type List<'a> = (&'a str, &'a [(&'a str, &'a str)]);

/// Fails, naming each, when an entry of `lists` is for a file that is not among `files`. The public tree is made without some of those files, so there
/// it passes.
pub fn check(files: &[String], lists: &[List<'_>]) -> Result<(), String> {
    if !files.iter().any(|file| file == PRIVATE_FILE) {
        return Ok(());
    }
    let gone: Vec<String> = lists
        .iter()
        .flat_map(|(list, entries)| entries.iter().map(move |(file, text)| (*list, *file, *text)))
        .filter(|(_, file, _)| !files.iter().any(|present| present == file))
        .map(|(list, file, text)| format!("{list}: {file} is not a file of the tree (its entry allows \"{}\")", short(text)))
        .collect();
    if gone.is_empty() {
        return Ok(());
    }
    Err(format!("brands: {} entries are for a file that is gone (move or remove each):\n  {}", gone.len(), gone.join("\n  ")))
}
