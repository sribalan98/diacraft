//! The language packs of the desktop downloads: their table, the licences it may hold and their section of the notices.
//!
//! The table is `packaging/language-packs.txt`, which `packaging/language-packs.sh` fetches and `packaging/packs.sh` holds a package to. A pack is data beside the
//! programs, so its licence is not one of `deny.toml`'s (those govern the crates): the table is held to a list of its own, [`PERMITTED`], and to the exceptions of
//! [`EXCEPTIONS`], each a pack and a licence by name.

use std::collections::HashSet;
use std::path::Path;

/// The table of packs, from the root of the repository.
pub const TABLE: &str = "packaging/language-packs.txt";

/// The licences a pack may be under without being named: permissive ones and MPL-2.0.
pub const PERMITTED: &[&str] = &["Apache-2.0", "BSD-3-Clause", "LicenseRef-BSD-Lebedev", "MIT", "MIT AND CC-BY-4.0", "MPL-2.0"];

/// The packs under any other licence, each named with the licence it is shipped under. A dictionary is a separate work shipped beside the programs and is not
/// linked into them. A pack is added here by a ruling; one that leaves the table leaves this list too.
pub const EXCEPTIONS: &[(&str, &str)] = &[
    ("da", "MPL-1.1"),
    ("de", "GPL-2.0-only OR GPL-3.0-only"),
    ("de-at", "GPL-2.0-only OR GPL-3.0-only"),
    ("de-ch", "GPL-2.0-only OR GPL-3.0-only"),
    ("it", "GPL-3.0-only"),
    ("pt-pt", "MPL-1.1"),
    ("sv", "LGPL-3.0-only"),
    ("sv-fi", "LGPL-3.0-only"),
];

/// A row of the table, as far as the notices need it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pack {
    pub locale: String,
    pub name: String,
    pub licence: String,
    pub upstream: String,
}

/// The rows of `table`.
///
/// # Errors
///
/// A row that has fewer columns than the table has, or none at all.
pub fn parse(table: &str) -> Result<Vec<Pack>, String> {
    let mut packs = Vec::new();
    for (at, line) in table.lines().enumerate() {
        if line.starts_with('#') || line.trim().is_empty() {
            continue;
        }
        let mut columns = line.split('\t').map(str::to_owned);
        let (Some(locale), Some(name), Some(licence), Some(upstream)) = (columns.next(), columns.next(), columns.next(), columns.next()) else {
            return Err(format!("{TABLE}: line {} has fewer than the columns locale, name, licence and upstream", at + 1));
        };
        packs.push(Pack { locale, name, licence, upstream });
    }
    if packs.is_empty() {
        return Err(format!("{TABLE}: names no pack"));
    }
    Ok(packs)
}

/// The rows of the table under `root`.
///
/// # Errors
///
/// The table cannot be read, or is not a table.
pub fn read(root: &Path) -> Result<Vec<Pack>, String> {
    let text = std::fs::read_to_string(root.join(TABLE)).map_err(|e| format!("{TABLE}: {e}"))?;
    parse(&text)
}

/// What stands in the way of shipping `packs`: a licence that is neither permitted nor the pack's named exception, a pack named twice, and an exception no row uses.
pub fn problems(packs: &[Pack]) -> Vec<String> {
    let mut found = Vec::new();
    let mut seen = HashSet::new();
    for pack in packs {
        if !seen.insert(pack.locale.as_str()) {
            found.push(format!("{TABLE}: the pack {} is named twice", pack.locale));
        }
        let permitted = PERMITTED.contains(&pack.licence.as_str());
        let excepted = EXCEPTIONS.iter().any(|(locale, licence)| *locale == pack.locale && *licence == pack.licence);
        if !permitted && !excepted {
            found.push(format!(
                "{TABLE}: the pack {} is under {}, which is neither a permitted licence nor its named exception (xtask/src/release/licenses/packs.rs)",
                pack.locale, pack.licence
            ));
        }
    }
    for (locale, licence) in EXCEPTIONS {
        if !packs.iter().any(|p| p.locale == *locale && p.licence == *licence) {
            found.push(format!("xtask/src/release/licenses/packs.rs: the exception for {locale} ({licence}) has no row in {TABLE}"));
        }
    }
    found
}

/// The notices of a desktop build: `text` with the packs' section before its end.
///
/// # Errors
///
/// `text` does not end as the notices do.
pub fn with_packs(text: &str, packs: &[Pack]) -> Result<String, String> {
    let end = super::render::end();
    let body =
        text.strip_suffix(end.as_str()).ok_or_else(|| "the notices do not end as they should: the language packs cannot be listed".to_owned())?;
    let number = if body.contains("\n6. ") { 7 } else { 6 };
    Ok(format!("{body}{}{end}", super::render::packs_section(number, packs)))
}
