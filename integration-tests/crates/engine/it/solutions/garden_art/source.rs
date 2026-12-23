//! The source of the artwork: the archive on `site/downloads/0.2.6/`, with the two stencils and the source index it holds.
//!
//! **Digests first.** The archive's SHA-256 and each stencil's are checked against the pins before a byte of them is read.

use std::path::{Path, PathBuf};

use diacraft_container::Work;
use diacraft_container::zip::Archive;
use diacraft_doc::Document;
use sha2::{Digest, Sha256};

/// The archive, from the repository's root.
const ARCHIVE: &str = "site/downloads/0.2.6/garden-panel-collections.zip";
/// The pinned SHA-256 digests of the release plan: the archive, and the two stencils inside it.
const ARCHIVE_SHA256: &str = "dbd75c4c77c54b099785c9c6b81ac3884b4ddd821f548f5e00b56dc7e12739c3";
const CROPS_SHA256: &str = "67f0ccc38853875eac58b73350fc44f6b249b2d11362fbb033154c414761e764";
const CLIPART_SHA256: &str = "d737050441726ff8604ad844ad466c420faf2931a9460a1aa6315824e928f4c9";

const CROPS: &str = "openfarm-crops.vssx";
const CLIPART: &str = "residential-electrical-clipart.vssx";
const INDEX: &str = "openfarm-source-index.tsv";

/// A row of the source index.
#[derive(Debug)]
pub struct IndexRow {
    pub name: String,
    pub svg: String,
}

/// The downloaded stencils and the index.
pub struct Source {
    pub crops: Document,
    pub clipart: Document,
    pub index: Vec<IndexRow>,
}

/// The root of the repository.
pub fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn check(bytes: &[u8], pinned: &str, what: &str) -> Result<(), String> {
    let found = digest(bytes);
    if found == pinned { Ok(()) } else { Err(format!("{what}: SHA-256 {found} is not the pinned {pinned}")) }
}

fn entry(archive: &mut Archive<'_>, name: &str) -> Result<Vec<u8>, String> {
    let at = archive.position(name).ok_or_else(|| format!("the archive holds no {name}"))?;
    archive.inflate(at, &mut Work::default()).map_err(|e| format!("{name}: {e}"))
}

fn stencil(bytes: &[u8], what: &str) -> Result<Document, String> {
    let (doc, _report) = diacraft_vsdx::read(bytes, &diacraft_vsdx::Limits::default()).map_err(|e| format!("{what}: {e}"))?;
    Ok(doc)
}

/// The SHA-256 of `bytes`, in hex.
pub fn digest(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|byte| format!("{byte:02x}")).collect()
}

/// Reads the source, digests first.
pub fn read() -> Result<Source, String> {
    let path = repo_root().join(ARCHIVE);
    let bytes = std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    check(&bytes, ARCHIVE_SHA256, ARCHIVE)?;
    let mut archive = Archive::read(&bytes, &diacraft_container::Limits::default()).map_err(|e| format!("{ARCHIVE}: {e}"))?;
    let crops = entry(&mut archive, CROPS)?;
    check(&crops, CROPS_SHA256, CROPS)?;
    let clipart = entry(&mut archive, CLIPART)?;
    check(&clipart, CLIPART_SHA256, CLIPART)?;
    let index = String::from_utf8(entry(&mut archive, INDEX)?).map_err(|e| format!("{INDEX}: {e}"))?;
    Ok(Source { crops: stencil(&crops, CROPS)?, clipart: stencil(&clipart, CLIPART)?, index: rows(&index)? })
}

/// The rows of the index: the columns `master_name` and `source_svg`, by the header.
fn rows(text: &str) -> Result<Vec<IndexRow>, String> {
    let mut lines = text.lines();
    let header: Vec<&str> = lines.next().ok_or_else(|| format!("{INDEX}: no header"))?.split('\t').collect();
    let column = |name: &str| header.iter().position(|h| *h == name).ok_or_else(|| format!("{INDEX}: no {name} column"));
    let (name, svg) = (column("master_name")?, column("source_svg")?);
    lines
        .filter(|l| !l.is_empty())
        .map(|line| {
            let cells: Vec<&str> = line.split('\t').collect();
            let get = |at: usize| cells.get(at).map(|c| (*c).to_owned()).ok_or_else(|| format!("{INDEX}: a short row: {line}"));
            Ok(IndexRow { name: get(name)?, svg: get(svg)? })
        })
        .collect()
}
