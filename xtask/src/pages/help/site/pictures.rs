//! The site's pictures (and fonts) by the name before their hash.

use super::{MAX_SITE_FILES, head_of};
use std::collections::BTreeMap;
use std::path::Path;

/// The folder of the site's pictures and fonts, named by their hashes.
const HASHED: &str = "site/assets/hashed";

/// A picture or font of the site.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Picture {
    /// Its address on the site.
    pub address: String,
    /// Its width in pixels (0 for a font).
    pub width: u32,
    /// Its height in pixels (0 for a font).
    pub height: u32,
}

/// The site's pictures (and fonts) by the name before their hash.
#[derive(Debug, Default)]
pub struct Pictures {
    pictures: BTreeMap<String, Picture>,
    fonts: BTreeMap<String, String>,
}

impl Pictures {
    /// The picture `name`.
    pub fn get(&self, name: &str) -> Option<&Picture> {
        self.pictures.get(name)
    }

    /// Reads the folder of the files named by their hashes.
    pub(super) fn read(root: &Path) -> Result<Pictures, String> {
        let mut out = Pictures::default();
        let folder = root.join(HASHED);
        let entries = std::fs::read_dir(&folder).map_err(|e| format!("help: cannot list {HASHED}: {e}"))?;
        let mut names: Vec<String> = entries.filter_map(Result::ok).filter_map(|e| e.file_name().into_string().ok()).collect();
        names.sort();
        for name in names.into_iter().take(MAX_SITE_FILES) {
            let mut parts = name.rsplitn(3, '.');
            let (Some(extension), Some(_hash), Some(stem)) = (parts.next(), parts.next(), parts.next()) else { continue };
            let address = format!("/assets/hashed/{name}");
            match extension {
                "webp" => {
                    let (width, height) =
                        webp_size(&head_of(&folder.join(&name), 32)?).ok_or_else(|| format!("help: {HASHED}/{name}: not a WebP picture"))?;
                    if out.pictures.insert(stem.to_owned(), Picture { address, width, height }).is_some() {
                        return Err(format!("help: {HASHED}: two pictures are named `{stem}`"));
                    }
                }
                "woff2" => {
                    out.fonts.insert(stem.to_owned(), address);
                }
                _ => {}
            }
        }
        Ok(out)
    }

    /// The preload of the font `name`.
    pub(super) fn preload(&self, name: &str) -> Result<String, String> {
        let address = self.fonts.get(name).ok_or_else(|| format!("help: {HASHED} has no font `{name}`"))?;
        Ok(format!("  <link rel=\"preload\" href=\"{address}\" as=\"font\" type=\"font/woff2\" crossorigin=\"anonymous\" />\n"))
    }
}

/// The width and height of a WebP picture, from the first bytes of its file.
fn webp_size(bytes: &[u8]) -> Option<(u32, u32)> {
    if bytes.get(..4)? != b"RIFF" || bytes.get(8..12)? != b"WEBP" {
        return None;
    }
    let le = |from: usize, len: usize| -> Option<u32> { Some(bytes.get(from..from + len)?.iter().rev().fold(0u32, |n, &b| (n << 8) | u32::from(b))) };
    match bytes.get(12..16)? {
        b"VP8X" => Some((le(24, 3)? + 1, le(27, 3)? + 1)),
        b"VP8L" if bytes.get(20) == Some(&0x2f) => {
            let bits = le(21, 4)?;
            Some(((bits & 0x3fff) + 1, ((bits >> 14) & 0x3fff) + 1))
        }
        b"VP8 " if bytes.get(23..26)? == [0x9d, 0x01, 0x2a] => Some((le(26, 2)? & 0x3fff, le(28, 2)? & 0x3fff)),
        _ => None,
    }
}
