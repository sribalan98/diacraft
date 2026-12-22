//! The media type of a save: a package states itself a drawing (`.odg`) or a template (`.otg`) twice,
//! in `mimetype` and in the manifest's root row, and a save keeps that kind unless
//! [`WriteOptions::variant`](super::super::super::WriteOptions::variant) asks for the other; then those two statements change and nothing else does.
//!
//! A save that asks for a kind always states it: in both places when the kind changes, and in `mimetype`, written as R2 asks, when the package's
//! `mimetype` is irregular, even with the model unedited. A save that asks for nothing copies an irregular `mimetype` when the model is unedited
//! and repairs it when the model is edited. `mimetype` is a changed entry like any other, and the root row's media type is replaced where
//! it lies ([`Manifest::state_root_media`]). A kind a manifest with no root media type cannot state is refused before the file is read
//! ([`WriteError::MediaType`]), and a signed package gets the note that its signature is gone. A retype of an unedited drawing makes
//! one edit ([`retyped_copy`]).

use std::collections::HashSet;

use super::super::super::bookkeeping::manifest::Manifest;
use super::super::super::{SaveNote, WriteError, WriteWork};
use super::super::package::archive::{self, Changes};
use crate::Variant;
use crate::limits::Limits;
use crate::package::{MANIFEST_PATH, MIMETYPE_PATH, Opened};

/// What a save that asked for a kind writes: the kind, and whether the manifest's root row says it in the text of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Retype {
    pub variant: Variant,
    /// The root row's media type is replaced: the row says another kind, or says nothing (an empty media type states nothing).
    pub root: bool,
}

/// What a save that asked for `asked` writes, or `None` when it writes nothing of the kind: nothing was asked, or what was asked is the kind the
/// package says it is (by its root row, else its `mimetype`) and its `mimetype` is as R2 asks.
///
/// * **The kind changes** (the package says another kind, or nothing, or two statements disagree and the root row, which wins, says another kind):
///   both statements are written. Refused with [`WriteError::MediaType`] when the package has no root row to state it in, or a root row with no
///   media type attribute: the save would leave one of the two places unchanged. An empty `manifest:media-type` is given the type.
/// * **The kind is the package's own and its `mimetype` is not as R2 asks**: `mimetype` is written as R2 asks, and the root row is
///   written only when it says nothing (an empty media type); a package with no root row is no reason to refuse, since nothing changes there.
pub(crate) fn wanted(opened: &Opened<'_>, asked: Option<Variant>) -> Result<Option<Retype>, WriteError> {
    let Some(variant) = asked else { return Ok(None) };
    let says = opened.media_type.as_deref().and_then(Variant::from_media_type);
    let root = opened.manifest.root();
    if says != Some(variant) {
        return match root {
            None => Err(WriteError::MediaType(
                "the manifest has no root entry (a row for the package itself, with the full path /) to state the media type in",
            )),
            Some(root) if root.media_type.is_none() => Err(WriteError::MediaType("the manifest's root entry has no media type to change")),
            Some(_) => Ok(Some(Retype { variant, root: true })),
        };
    }
    if opened.mimetype_regular {
        return Ok(None);
    }
    let differs = root.and_then(|r| r.media_type.as_deref()).is_some_and(|media| media != variant.media_type());
    Ok(Some(Retype { variant, root: differs }))
}

/// Puts the `mimetype` of `variant` into `changes`: the entry's own bytes replaced when it is as R2 asks, so that its headers are kept, and
/// `mimetype` written anew, first and stored, when it is not.
pub(crate) fn state_mimetype(opened: &Opened<'_>, variant: Variant, changes: &mut Changes) {
    let media = variant.media_type();
    if opened.mimetype_regular {
        changes.replace.insert(MIMETYPE_PATH.to_owned(), media.as_bytes().to_vec());
    } else {
        changes.mimetype = Some(media.to_owned());
    }
}

/// The package of `opened` with what `retype` says written and every other entry copied as it is, and what the save says: an unedited drawing saved
/// as the other kind, or with a `mimetype` as R2 asks.
pub(crate) fn retyped_copy(
    opened: &mut Opened<'_>,
    retype: Retype,
    limits: &Limits,
    work: &mut WriteWork,
) -> Result<(Vec<u8>, Vec<SaveNote>), WriteError> {
    let mut changes = Changes::default();
    state_mimetype(opened, retype.variant, &mut changes);
    if retype.root {
        let bytes = std::mem::take(&mut opened.manifest_bytes);
        let mut manifest = Manifest::scan(&bytes, limits, work)?;
        manifest.state_root_media(retype.variant.media_type())?;
        changes.replace.insert(MANIFEST_PATH.to_owned(), manifest.edit(&HashSet::new(), &[], limits, work)?);
        opened.manifest_bytes = bytes;
    }
    let made = archive::assemble(opened, &changes, limits, work)?;
    check_made(&made, retype, limits, work)?;
    let notes = if opened.signed { vec![SaveNote::SignatureStale] } else { Vec::new() };
    Ok((made, notes))
}

/// Checks the package a save made: it opens, says it is the kind that was asked for, its `mimetype` is as R2 asks and agrees with the root row (a
/// regular `mimetype` is one that does), and the root row says the kind when the save wrote it, so that a program that tells the package by its
/// first bytes tells the same kind as one that reads the manifest.
pub(crate) fn check_made(bytes: &[u8], retype: Retype, limits: &Limits, work: &mut WriteWork) -> Result<(), WriteError> {
    let made = crate::package::open(bytes, limits, &mut work.package).map_err(|e| WriteError::SelfCheck(format!("{e} ({})", e.class())))?;
    let media = retype.variant.media_type();
    let root = made.manifest.root().and_then(|r| r.media_type.as_deref());
    if made.media_type.as_deref() != Some(media) || !made.mimetype_regular || (retype.root && root != Some(media)) {
        return Err(WriteError::SelfCheck(
            "the package made does not state the media type that was asked for, in `mimetype` and in the manifest's root entry".to_owned(),
        ));
    }
    Ok(())
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/splice/package/media/tests.rs"]
mod tests;
