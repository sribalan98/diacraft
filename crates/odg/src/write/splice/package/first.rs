//! The first save of a new drawing: a package DiaCraft made for a drawing with no file holds no
//! thumbnail, and a save that is no edit copies it as it is.
//!
//! [`copy_with_thumbnail`] adds the thumbnail R25 lists when [`WriteOptions::first_save`](super::super::super::WriteOptions::first_save) says the
//! save is the first and a thumbnail is passed, and changes nothing else: the picture is a new deflated entry before `META-INF/manifest.xml` when the
//! manifest is last, else at the end; the manifest gets one `image/png` row after the last, unless it lists the thumbnail already; the
//! kind asked for is stated as for any unedited save ([`media`]). No part is read, and `meta.xml` keeps the package's generator. A package that has a
//! thumbnail keeps it, and only the caller knows whether a drawing was saved before. A flat drawing has no thumbnail ([`super::flat`]).

use std::collections::HashSet;

use diacraft_container::zip::Method;

use super::super::super::bookkeeping::manifest::Manifest;
use super::super::super::bookkeeping::meta::THUMBNAIL;
use super::super::super::{SaveNote, WriteError, WriteWork};
use super::super::package::archive::{self, Changes};
use super::media::{self, Retype};
use crate::limits::Limits;
use crate::package::{MANIFEST_PATH, Opened};

/// The package of `opened` with `thumbnail` added and its manifest row, and the kind `retype` states written when there is one; every other entry is copied as
/// it is. The caller has checked the picture ([`super::super::super::bookkeeping::meta::check_thumbnail`]) and that the package has no thumbnail entry.
pub(crate) fn copy_with_thumbnail(
    opened: &mut Opened<'_>,
    thumbnail: &[u8],
    retype: Option<Retype>,
    limits: &Limits,
    work: &mut WriteWork,
) -> Result<(Vec<u8>, Vec<SaveNote>), WriteError> {
    let mut changes = Changes::default();
    if let Some(retype) = retype {
        media::state_mimetype(opened, retype.variant, &mut changes);
    }
    changes.add.push((THUMBNAIL.to_owned(), thumbnail.to_vec(), Method::Deflated));
    // The manifest: a row for the picture unless it lists one, and the root row's text when the kind changes. One scan, one splice.
    let rows: Vec<(String, String)> =
        if opened.manifest.entry(THUMBNAIL).is_some() { Vec::new() } else { vec![(THUMBNAIL.to_owned(), "image/png".to_owned())] };
    let root_media = retype.filter(|r| r.root).map(|r| r.variant.media_type());
    if !rows.is_empty() || root_media.is_some() {
        let bytes = std::mem::take(&mut opened.manifest_bytes);
        let mut manifest = Manifest::scan(&bytes, limits, work)?;
        if let Some(media) = root_media {
            manifest.state_root_media(media)?;
        }
        changes.replace.insert(MANIFEST_PATH.to_owned(), manifest.edit(&HashSet::new(), &rows, limits, work)?);
        opened.manifest_bytes = bytes;
    }
    let made = archive::assemble(opened, &changes, limits, work)?;
    if let Some(retype) = retype {
        media::check_made(&made, retype, limits, work)?;
    }
    check_made(&made, thumbnail, limits, work)?;
    let notes = if opened.signed { vec![SaveNote::SignatureStale] } else { Vec::new() };
    Ok((made, notes))
}

/// Checks the package the save made: it opens, holds the thumbnail with the size of the bytes that were passed, and the manifest lists it (a manifest that
/// listed it twice already is the file's own, kept as it is).
fn check_made(bytes: &[u8], thumbnail: &[u8], limits: &Limits, work: &mut WriteWork) -> Result<(), WriteError> {
    let made = crate::package::open(bytes, limits, &mut work.package).map_err(|e| WriteError::SelfCheck(format!("{e} ({})", e.class())))?;
    let held = made.archive.position(THUMBNAIL).and_then(|at| made.archive.entries().get(at)).map(|e| e.size);
    let listed = made.manifest.entry(THUMBNAIL).is_some();
    if held != Some(thumbnail.len() as u64) || !listed {
        return Err(WriteError::SelfCheck("the package made does not hold the thumbnail and list it in its manifest".to_owned()));
    }
    Ok(())
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/splice/package/first/tests.rs"]
mod tests;
