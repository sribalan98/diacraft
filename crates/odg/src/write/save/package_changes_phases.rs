//! The phases of the package-level changes of an edited save: the generator, the thumbnail, the mimetype, the manifest's rows and the manifest itself.

use std::collections::HashSet;

use diacraft_container::zip::Method;

use crate::limits::Limits;
use crate::package::{MANIFEST_PATH, Opened};
use crate::write::splice::package::PackageChanges;
use crate::write::splice::package::archive::Changes;
use crate::write::{Manifest, SaveNote, WriteError, WriteOptions, WriteWork, bookkeeping::meta, media_for};
use crate::write::{splice, splice::count::Counted};

/// The package-level changes of an edited save: the generator, the thumbnail, the `mimetype` and the manifest rows.
pub(in crate::write) fn run(args: PackageChanges<'_, '_>) -> Result<(), WriteError> {
    let PackageChanges { opened, options, version, gone: row_removals, rows: new_rows, changes, notes, work } = args;
    let limits = &options.limits;
    let mut rows = new_rows;
    write_generator(opened, options, version, changes, notes, &mut rows, work)?;
    write_thumbnail(opened, options, changes, &mut rows)?;
    state_mimetype(opened, changes);
    add_omitted_rows(opened, changes, &mut rows, work);
    let root_media = root_media(changes);
    if rows.is_empty() && row_removals.is_empty() && root_media.is_none() {
        return Ok(());
    }
    write_manifest(opened, limits, row_removals, &rows, root_media, changes, work)
}

/// Writes DiaCraft's generator into `meta.xml`, or makes the file's meta as the save asks, keeping a model writer's meta when it is as read.
fn write_generator(
    opened: &mut Opened<'_>,
    options: &WriteOptions,
    version: Option<&str>,
    changes: &mut Changes,
    notes: &mut Vec<SaveNote>,
    rows: &mut Vec<(String, String)>,
    work: &mut WriteWork,
) -> Result<(), WriteError> {
    let limits = &options.limits;
    // The generator, unless the model writer says the content is as it was read and the package it made holds the generator the model holds.
    // A `meta.xml` the save wrote from the model (an edit of the title or the properties) is stamped as the file's own would be.
    let written =
        changes.replace.get_mut("meta.xml").or_else(|| changes.add.iter_mut().find(|(name, _, _)| name == "meta.xml").map(|(_, bytes, _)| bytes));
    if let Some(bytes) = written {
        match meta::with_generator(bytes, options.modified.as_deref(), limits, work)? {
            Some(new) => *bytes = new,
            None => notes.push(SaveNote::MetaNotUpdated),
        }
    } else {
        match opened.archive.position("meta.xml") {
            // The model writer wrote `meta.xml` as the model holds it: it is left as it is.
            Some(_) if work.keep_meta => {}
            Some(at) => {
                let bytes = opened.archive.inflate(at, &mut work.package).map_err(WriteError::Package)?;
                match meta::with_generator(&bytes, options.modified.as_deref(), limits, work)? {
                    Some(new) => {
                        changes.replace.insert("meta.xml".to_owned(), new);
                    }
                    None => notes.push(SaveNote::MetaNotUpdated),
                }
            }
            None => {
                changes.add.push(("meta.xml".to_owned(), meta::new_meta(version, options.modified.as_deref()).into_bytes(), Method::Deflated));
                rows.push(("meta.xml".to_owned(), "text/xml".to_owned()));
            }
        }
    }
    Ok(())
}

/// Writes the save's thumbnail into the package when the options give one, and adds its manifest row when the package lacks one.
fn write_thumbnail(
    opened: &mut Opened<'_>,
    options: &WriteOptions,
    changes: &mut Changes,
    rows: &mut Vec<(String, String)>,
) -> Result<(), WriteError> {
    // The thumbnail.
    if let Some(png) = &options.thumbnail {
        if opened.archive.position(meta::THUMBNAIL).is_some() {
            changes.replace.insert(meta::THUMBNAIL.to_owned(), png.clone());
        } else {
            changes.add.push((meta::THUMBNAIL.to_owned(), png.clone(), Method::Deflated));
            // A manifest that lists the thumbnail already (and has no entry for it: a row for a file the package lacks stays) gets no second row, as a first
            // save gives it none (`first.rs`).
            if opened.manifest.entry(meta::THUMBNAIL).is_none() {
                rows.push((meta::THUMBNAIL.to_owned(), "image/png".to_owned()));
            }
        }
    }
    Ok(())
}

/// States the kind asked for in `mimetype`, or writes the regular mimetype when the package's is not.
fn state_mimetype(opened: &mut Opened<'_>, changes: &mut Changes) {
    // The kind asked for, when it is not the file's own, is stated in `mimetype` and in the manifest's root row below; a `mimetype` that is
    // not as R2 asks is written as it asks, with the media type the package says it is.
    match changes.retype {
        Some(retype) => splice::package::media::state_mimetype(opened, retype.variant, changes),
        None if !opened.mimetype_regular => changes.mimetype.clone_from(&opened.media_type),
        None => {}
    }
}

/// Adds a manifest row for every file of the package the manifest omitted, after the last row, counting its probes and comparisons.
fn add_omitted_rows(opened: &mut Opened<'_>, changes: &Changes, rows: &mut Vec<(String, String)>, work: &mut WriteWork) {
    // The files the manifest omitted get a row, after the last. The names queued are kept in a set: a look through the rows for each entry
    // is quadratic in the entries.
    // Each of the three sets is of counted names, so that the comparisons a look makes are counted and a look that walks the set is seen.
    let compared_before = splice::count::compared();
    let mut probes = 0u64;
    {
        let mut queued: HashSet<Counted<String>> = rows.iter().map(|(n, _)| Counted(n.clone())).collect();
        let dropped: HashSet<Counted<&str>> = changes.remove.iter().map(|n| Counted(n.as_str())).collect();
        let listed: HashSet<Counted<&str>> = opened.manifest.entries.iter().map(|e| Counted(e.full_path.as_str())).collect();
        for entry in opened.archive.entries().iter().filter(|e| !e.folder) {
            probes += 1;
            let named = entry.name == "mimetype" || entry.name.starts_with("META-INF/") || dropped.contains(&Counted(entry.name.as_str()));
            if named {
                continue;
            }
            probes += 1;
            if !listed.contains(&Counted(entry.name.as_str())) {
                probes += 1;
                if queued.insert(Counted(entry.name.clone())) {
                    rows.push((entry.name.clone(), media_for(&entry.name).to_owned()));
                }
            }
        }
    }
    work.manifest_probes = work.manifest_probes.saturating_add(probes);
    work.manifest_compares = work.manifest_compares.saturating_add(splice::count::compared().saturating_sub(compared_before));
}

/// The media type the manifest's root row gets when the kind changed or the root row says none.
fn root_media(changes: &Changes) -> Option<&'static str> {
    // The root row's media type is written when the kind changes (or the row says nothing); a kind that is the package's own leaves the row as it is.
    changes.retype.filter(|r| r.root).map(|r| r.variant.media_type())
}

/// Scans the manifest, writes the root media type when needed, removes and adds the rows, and keeps the manifest when the reader would take it.
fn write_manifest(
    opened: &mut Opened<'_>,
    limits: &Limits,
    row_removals: &HashSet<String>,
    rows: &[(String, String)],
    root_media: Option<&'static str>,
    changes: &mut Changes,
    work: &mut WriteWork,
) -> Result<(), WriteError> {
    let bytes = std::mem::take(&mut opened.manifest_bytes);
    let mut manifest = Manifest::scan(&bytes, limits, work)?;
    if let Some(media) = root_media {
        manifest.state_root_media(media)?;
    }
    let edited_manifest = manifest.edit(row_removals, rows, limits, work)?;
    // A manifest the reader would refuse is no manifest to write: the rows that were added (a picture's, a file the manifest omitted) may take it past its cap.
    if edited_manifest.len() as u64 > limits.max_manifest_bytes {
        return Err(WriteError::Limit { what: "bytes in the manifest", max: limits.max_manifest_bytes });
    }
    changes.replace.insert(MANIFEST_PATH.to_owned(), edited_manifest);
    opened.manifest_bytes = bytes;
    Ok(())
}
