//! The assets the web build fetches: what the page's manifest says of them, read and judged without a browser.
//!
//! The data the module does not carry (the splash picture, the cover, the licence list: `diacraft_ui_egui::Asset`) is in hashed files of the app's site beside the app, and `manifest.json` at its root, which
//! `cargo xtask site --web` writes, names each file with its size and its SHA-256. The loader (`start.js`) reads the manifest and hands its text to the program; [`parse`] is the program's
//! reading of it. **A manifest is not trusted to be small or well formed**: its text is bounded, a name is a file of the site's `assets/` folder and nothing else, a size is at most the
//! window's limit for that asset ([`Asset::limit`]), and a digest is 64 hexadecimal digits. An entry that fails is that asset's failure in words, and the others are not touched.

#[cfg(target_arch = "wasm32")]
pub(crate) mod web;

use diacraft_engine::proof::English;
use diacraft_ui_egui::{Asset, DictionaryFile, EnglishDictionaries};
use serde_json::Value;

/// The most bytes of manifest the program reads. The file is under 2 KB.
pub const MAX_MANIFEST_BYTES: usize = 64 * 1024;

/// The folder of the site, beside the app, that holds the assets.
pub const ASSET_DIR: &str = "assets/";

/// What the manifest says of one asset.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    /// The file, from the app's folder: `assets/name-hash.ext`.
    pub file: String,
    /// Its size in bytes: no more than [`Asset::limit`], and exactly what is read.
    pub bytes: usize,
    /// Its SHA-256.
    pub sha256: [u8; 32],
}

/// What each asset has in the manifest: its entry, or the words for why it has none.
pub type Table = [(Asset, Result<Entry, String>); Asset::ALL.len()];

/// Reads the `assets` of the manifest's text. Every asset has an answer: an entry, or why not (the manifest has none for it, or its entry is not what it must be). A text that is not a
/// manifest at all fails every asset with the same words.
pub fn parse(text: &str) -> Table {
    let whole = |why: String| Asset::ALL.map(|asset| (asset, Err(why.clone())));
    if text.len() > MAX_MANIFEST_BYTES {
        return whole(format!("the page's manifest is longer than {MAX_MANIFEST_BYTES} bytes"));
    }
    let value: Value = match serde_json::from_str(text) {
        Ok(value) => value,
        Err(e) => return whole(format!("the page's manifest is not JSON ({e})")),
    };
    let Some(assets) = value.get("assets").and_then(Value::as_object) else {
        return whole("the page's manifest lists no assets".to_owned());
    };
    Asset::ALL.map(|asset| {
        let entry = match assets.get(asset.key()) {
            Some(entry) => entry_of(asset, entry),
            None => Err(format!("the page's manifest has no file for {}", asset.words())),
        };
        (asset, entry)
    })
}

fn entry_of(asset: Asset, value: &Value) -> Result<Entry, String> {
    let bad = |what: &str| format!("the page's manifest has {what} for {}", asset.words());
    let file = value.get("file").and_then(Value::as_str).ok_or_else(|| bad("no file name"))?;
    if !is_asset_file(file) {
        return Err(bad("a file name that is not a file of the site's assets folder"));
    }
    let bytes = value.get("bytes").and_then(Value::as_u64).ok_or_else(|| bad("no size"))?;
    let bytes =
        usize::try_from(bytes).ok().filter(|n| *n > 0 && *n <= asset.limit()).ok_or_else(|| bad("a size that is not one the window takes"))?;
    let digest = value.get("sha256").and_then(Value::as_str).ok_or_else(|| bad("no digest"))?;
    let sha256 = hex32(digest).ok_or_else(|| bad("a digest that is not 64 hexadecimal digits"))?;
    Ok(Entry { file: file.to_owned(), bytes, sha256 })
}

/// Whether `file` is a file of the site's assets folder, by a plain name: `assets/` and then letters, digits, `.`, `-` and `_`, no further folder, no name that starts with a dot, nothing that
/// could leave the folder or name another site.
pub fn is_asset_file(file: &str) -> bool {
    let Some(name) = file.strip_prefix(ASSET_DIR) else { return false };
    !name.is_empty()
        && name.len() <= 128
        && !name.starts_with('.')
        && name.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_'))
        && !name.contains("..")
}

/// 64 hexadecimal digits (either case) as 32 bytes.
pub fn hex32(text: &str) -> Option<[u8; 32]> {
    // Every byte a hexadecimal digit, first: `u8::from_str_radix` alone takes a leading `+`.
    if text.len() != 64 || !text.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let mut out = [0u8; 32];
    for (slot, pair) in out.iter_mut().zip(text.as_bytes().chunks(2)) {
        let digits = std::str::from_utf8(pair).ok()?;
        *slot = u8::from_str_radix(digits, 16).ok()?;
    }
    Some(out)
}

/// Where the English dictionaries of a page come from, when `listed` says whether its manifest has a file for an asset: all eight files, or none of them.
pub fn english_dictionaries(listed: impl Fn(Asset) -> bool) -> EnglishDictionaries {
    let all = English::ALL
        .into_iter()
        .all(|english| [DictionaryFile::Aff, DictionaryFile::Dic].into_iter().all(|file| listed(Asset::Dictionary(english, file))));
    if all { EnglishDictionaries::Fetched } else { EnglishDictionaries::Unavailable }
}

/// The words for a download that came out the wrong length: the file the manifest named is not the file the site served.
pub fn wrong_length(asset: Asset, expected: usize, got: usize) -> String {
    let which = if got > expected { "longer" } else { "shorter" };
    format!("{} came {which} than the manifest says ({got} bytes, not {expected})", asset.words())
}

/// The words for a download whose digest is not the manifest's.
pub fn wrong_digest(asset: Asset) -> String {
    format!("{} does not match the digest in the manifest (the download is damaged)", asset.words())
}

#[cfg(test)]
#[path = "../../../unit-tests/apps/diacraft-web/src/assets/tests.rs"]
mod tests;
