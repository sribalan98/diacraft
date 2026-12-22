//! What a browser is told to keep: `_headers` read the way Cloudflare Pages applies it ([`Headers`]), and the rules that hold the result ([`check`]).
//!
//! A file is kept for good only if its name is the hash of its own bytes, or a release could stay in browsers for a year. Every other file is asked
//! about on every visit. docs/web-app.md, "Caching", has the forms of such a name, the files that are not kept and the faults the check finds.

mod headers;
mod pattern;
mod summary;

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use super::parts;
pub(super) use headers::Headers;
pub(super) use pattern::Pattern;
pub(super) use summary::Summary;

/// A year in seconds: what a file kept for good is given as its `max-age`.
pub(super) const YEAR: u64 = 31_536_000;

/// The most files the check looks at, and the most it reads of one (it reads a file to hash it, and only when its name looks like a hash).
const MAX_FILES: usize = 4096;
pub(super) const MAX_READ: u64 = 32 * 1024 * 1024;

/// The extension of a stencil file, whose name carries 16 digits between two dots (`<id>.<16 digits>.diacraft-stencil`, as the generator names it).
const STENCIL_EXTENSION: &str = "diacraft-stencil";

/// The directives of a `Cache-Control` value that matter here.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub(super) struct Cache {
    pub(super) max_age: Option<u64>,
    pub(super) s_maxage: Option<u64>,
    pub(super) immutable: bool,
    pub(super) no_store: bool,
    pub(super) no_cache: bool,
}

/// Which of the two sites a folder is: the pages, or the web app. They are deployed to two Pages projects, each with its own `_headers`, and a page of each is held to its own policy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Kind {
    /// The pages of `site/`, for `https://diacraft.dev`: the strict policy of [`headers::csp`].
    Pages,
    /// The web app, for `https://diacraft.app`, with its start page at the root: the policy of [`headers::app_csp`].
    App,
}

/// How a file's name stands to its bytes.
enum Named<'a> {
    /// The name carries the beginning of the SHA-256 of the file's bytes.
    Own,
    /// The name carries digits that are not the file's: `carried`, and the digits the bytes have, as many.
    Foreign { carried: &'a str, actual: String },
    /// The name carries no hash.
    Plain,
}

/// What a path is sent with: header name (lower case) to its values, in the order the rules added them.
pub(super) type Resolved = BTreeMap<String, Vec<String>>;

impl Cache {
    /// `immutable` and a `max-age` of a year or more, and nothing that says not to keep it.
    pub(super) fn lasts_a_year(&self) -> bool {
        self.immutable && self.max_age.is_some_and(|age| age >= YEAR) && !self.no_store && !self.no_cache
    }

    /// Anything that lets a browser or a shared cache use its copy without asking.
    pub(super) fn long_lived(&self) -> bool {
        self.immutable || self.max_age.is_some_and(|age| age > 0) || self.s_maxage.is_some_and(|age| age > 0)
    }
}

/// A number of seconds: digits only. A number too large for 64 bits is a very long life, and not none.
fn seconds(text: &str) -> Option<u64> {
    if text.is_empty() || !text.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    Some(text.parse::<u64>().unwrap_or(u64::MAX))
}

pub(super) fn cache_control(value: &str) -> Cache {
    let mut cache = Cache::default();
    for directive in value.split(',') {
        let (name, argument) = match directive.split_once('=') {
            Some((name, argument)) => (name.trim(), Some(argument.trim().trim_matches('"'))),
            None => (directive.trim(), None),
        };
        match name.to_ascii_lowercase().as_str() {
            "max-age" => cache.max_age = argument.and_then(seconds),
            "s-maxage" => cache.s_maxage = argument.and_then(seconds),
            "immutable" => cache.immutable = true,
            "no-store" => cache.no_store = true,
            "no-cache" => cache.no_cache = true,
            _ => {}
        }
    }
    cache
}

fn is_lower_hex(text: &str) -> bool {
    text.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// `<stem>-<16 digits>`: the digits of the end of `base`, when something comes before the dash.
fn dashed(base: &str) -> Option<&str> {
    let split = base.len().checked_sub(17)?;
    let (stem, rest) = (base.get(..split)?, base.get(split..)?);
    let digits = rest.strip_prefix('-')?;
    (!stem.is_empty() && is_lower_hex(digits)).then_some(digits)
}

/// `<stem>.<12 digits>` (the site's pictures), or `<stem>.<16 digits>` for a stencil file (`extension` is [`STENCIL_EXTENSION`]) and no other.
fn dotted<'a>(base: &'a str, extension: &str) -> Option<&'a str> {
    let (stem, digits) = base.rsplit_once('.')?;
    let wanted = if extension == STENCIL_EXTENSION { 16 } else { 12 };
    (!stem.is_empty() && digits.len() == wanted && is_lower_hex(digits)).then_some(digits)
}

/// The hexadecimal digits a file name carries as its hash, if its shape is one of a hashed file's: `<stem>-<16 digits>.<ext>` (the parts of the module, the data beside them, the files
/// Trunk made), `<stem>.<12 digits>.<ext>` (the site's pictures) or `<stem>.<16 digits>.diacraft-stencil` (the stencil files of the app). Only the name of the file counts, and not the folders: a folder named by a hash of something else is no hash of this file.
pub(super) fn name_hash(name: &str) -> Option<&str> {
    let file = name.rsplit('/').next()?;
    let (base, extension) = file.rsplit_once('.')?;
    if extension.is_empty() {
        return None;
    }
    dashed(base).or_else(|| dotted(base, extension))
}

/// The request paths a file is served at: a page by its name with and without `.html`, a folder's `index.html` by the folder and by its name.
pub(super) fn request_paths(name: &str) -> Vec<String> {
    if name == "index.html" {
        return vec!["/".to_owned(), "/index.html".to_owned()];
    }
    if let Some(folder) = name.strip_suffix("/index.html") {
        return vec![format!("/{folder}/"), format!("/{name}")];
    }
    if let Some(stem) = name.strip_suffix(".html") {
        return vec![format!("/{stem}"), format!("/{name}")];
    }
    vec![format!("/{name}")]
}

/// The one policy a page is sent with, and as strict as the site holds it (the pages' own, or the app's).
fn policy(name: &str, path: &str, resolved: &Resolved, kind: Kind) -> Result<(), String> {
    let values = resolved.get("content-security-policy").map(Vec::as_slice).unwrap_or(&[]);
    match values {
        [] => Err(format!("{name}: at {path} Pages would send no content security policy")),
        [one] => {
            let held = match kind {
                Kind::Pages => super::headers::csp(one),
                Kind::App => super::headers::app_csp(one),
            };
            held.map_err(|e| format!("{name}: at {path} the policy is not the one the site holds: {e}"))
        }
        many => Err(format!(
            "{name}: at {path} Pages would send {} content security policies, joined with a comma, and a browser would apply them all: `! Content-Security-Policy` before the one that replaces the page's",
            many.len()
        )),
    }
}

/// A file of `dir`, read whole: a regular file (no link) of at most [`MAX_READ`] bytes.
fn read_in(dir: &Path, name: &str) -> Result<Vec<u8>, String> {
    let path = dir.join(name);
    let meta = fs::symlink_metadata(&path).map_err(|e| format!("{name}: {e}"))?;
    if !meta.is_file() || meta.len() > MAX_READ {
        return Err(format!("{name}: expected a regular file of at most {MAX_READ} bytes"));
    }
    fs::read(&path).map_err(|e| format!("{name}: {e}"))
}

/// [`check`] for the folder `dir` that holds `_headers` and `names` (its files, from `inventory`), a site of this `kind`.
pub(super) fn check_dir(dir: &Path, names: &[String], kind: Kind) -> Result<Summary, String> {
    let text = String::from_utf8(read_in(dir, "_headers")?).map_err(|_| "_headers: expected UTF-8".to_owned())?;
    check(&text, names, &|name| read_in(dir, name), kind)
}

/// Checks the `_headers` text against the files of the folder it is deployed with (`files`: their paths from the folder, `/` separated; `read` gives the bytes of one, and is asked
/// for a file whose name looks like a hash only), a site of this `kind`. Fails at the first fault, naming the file and the address.
///
/// For every file it asks what Pages would send at every address the file is served at:
///
/// - a file whose name is not the hash of its bytes is not given `immutable`, nor a `max-age` or `s-maxage` above 0;
/// - a file whose name is its own hash is given `immutable` and a year, or a visitor asks about it again on every visit;
/// - two `Cache-Control` values for one address are refused: they would be sent as one joined value, which a browser reads by its own rule;
/// - every page is sent with one content security policy, as strict as the site of this [`Kind`] holds it.
pub(super) fn check(headers_text: &str, files: &[String], read: &dyn Fn(&str) -> Result<Vec<u8>, String>, kind: Kind) -> Result<Summary, String> {
    let rules = Headers::parse(headers_text).map_err(|e| format!("_headers: {e}"))?;
    if files.len() > MAX_FILES {
        return Err(format!("more than {MAX_FILES} files: the check reads no more than that"));
    }
    let mut names: Vec<&str> = files.iter().map(String::as_str).filter(|name| *name != "_headers").collect();
    names.sort_unstable();
    let mut summary = Summary::default();
    for name in names {
        let named = match name_hash(name) {
            None => Named::Plain,
            Some(carried) => {
                let digest = parts::sha256(&read(name)?);
                if digest.starts_with(carried) {
                    Named::Own
                } else {
                    Named::Foreign { carried, actual: digest.get(..carried.len()).unwrap_or(&digest).to_owned() }
                }
            }
        };
        for path in request_paths(name) {
            let resolved = rules.resolve(&path);
            let values = resolved.get("cache-control").map(Vec::as_slice).unwrap_or(&[]);
            if values.len() > 1 {
                return Err(format!(
                    "{name}: at {path} Pages would send {} Cache-Control values joined as one (`{}`): a header that two rules set is joined with a comma, and what a browser makes of that is its own; `! Cache-Control` first takes the earlier away",
                    values.len(),
                    values.join(", ")
                ));
            }
            let shown = values.first().map_or("no Cache-Control", String::as_str);
            let cache = values.first().map(|value| cache_control(value)).unwrap_or_default();
            match &named {
                Named::Own if !cache.lasts_a_year() => {
                    return Err(format!(
                        "{name}: is named by the hash of its own bytes, and at {path} `_headers` gives it `{shown}`: it must be `immutable` for a year (max-age={YEAR}), or a visitor asks about it again on every visit"
                    ));
                }
                Named::Foreign { carried, actual } if cache.long_lived() => {
                    return Err(format!(
                        "{name}: is not named by a hash of its own bytes (its name carries `{carried}` and its bytes hash to `{actual}`), and at {path} `_headers` gives it `{shown}`: a file that changes under its name must be asked about on every visit, or a release could stay in browsers for a year"
                    ));
                }
                Named::Plain if cache.long_lived() => {
                    return Err(format!(
                        "{name}: is not named by a hash of its own bytes, and at {path} `_headers` gives it `{shown}`: a file that changes under its name must be asked about on every visit, or a release could stay in browsers for a year"
                    ));
                }
                _ => {}
            }
            if name.ends_with(".html") {
                policy(name, &path, &resolved, kind)?;
            }
        }
        if matches!(named, Named::Own) {
            summary.kept += 1;
        } else {
            summary.revalidated += 1;
        }
        if name.ends_with(".html") {
            summary.pages += 1;
        }
    }
    Ok(summary)
}

#[cfg(test)]
#[path = "../../../unit-tests/xtask/src/site/cache/tests.rs"]
mod tests;
