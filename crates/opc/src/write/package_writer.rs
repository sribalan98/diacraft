//! A package being written.

use std::collections::BTreeSet;

use diacraft_container::ContainerError;
use diacraft_container::zip::{Add, ArchiveWriter, Method, Pack, Workers};

use super::WriteError;
use super::folded::Folded;

use crate::archive::is_under;
use crate::content_types::{self, CONTENT_TYPES_ITEM, ContentTypes};
use crate::limits::{Limits, MAX_PART_NAME_BYTES};
use crate::name::{fold, from_item_name};

/// Extensions of parts that are stored and not deflated: pictures that are compressed already, and packages embedded whole.
const STORED_EXTENSIONS: [&str; 14] = ["png", "jpg", "jpeg", "gif", "vsdx", "vsdm", "vssx", "vssm", "vstx", "vstm", "docx", "xlsx", "pptx", "zip"];

/// A part that passed the checks of [`PackageWriter::add_with`], and what it is written as.
struct Planned {
    /// The name of its item.
    item: String,
    /// Its folded name.
    folded: Folded,
    /// Whether it is deflated (stored all the same when that does not make it smaller) and not stored.
    deflated: bool,
}

/// A package being written: `[Content_Types].xml` first, as the first item, then the parts in the order they should have, each
/// written as it is added, so nothing is held twice. **What it promises**, each of which a test reads back with the reader of this crate:
///
/// * **Only legal names and methods**. A part name is checked by the rules the reader applies: the name, as an item name, has to
///   come back from the reader as the same part. A name the reader would refuse, two names that compare equal, and a name that is a path
///   prefix of another are errors. The item name is [`item_name`]'s.
/// * **A type for every part**. A part the content types stream gives no type to is an error and not a package a reader would
///   take for generic XML.
/// * **Which method**: `.png`, `.jpg`, `.jpeg`, `.gif` and the extensions of packages that are embedded whole are stored, as the
///   sample files R28 counts store them, and everything else is deflated; a part that deflate does not make smaller is stored. A part
///   over 4 MiB is deflated at the fast level, since a person waits for a save and the size of the file is not content.
/// * **The container's promises** (`ArchiveWriter`): local and central headers agree, with no data descriptor, extra field,
///   comment or encryption, methods 0 and 8 only, and the time 1980-01-01 00:00, so the same parts always give the same bytes.
///   No ZIP64: the format needs it past 4 GiB or 65,535 items, and this crate reads at most 50,000 parts and 1 GiB of them, so a
///   package the writer cannot hold is [`WriteError::TooLarge`] or [`WriteError::TooMany`], not a file of the wrong shape.
pub struct PackageWriter {
    pub(super) archive: ArchiveWriter,
    types: ContentTypes,
    /// The folded names of the parts added, for the duplicate and prefix rules: no name is the prefix of another, so the one name that is
    /// above a new name is the one before it, and the one that is under it is the one after it.
    names: BTreeSet<Folded>,
}

impl PackageWriter {
    /// A package whose first item is `content_types`, the bytes of `[Content_Types].xml`. They are read here, within the default limits: a
    /// stream that does not read, or is not `Types`, is an error and nothing is written.
    pub fn new(content_types: &[u8]) -> Result<PackageWriter, WriteError> {
        let (types, _) = content_types::parse(content_types, &Limits::default()).map_err(WriteError::BadContentTypes)?;
        let mut writer = PackageWriter { archive: ArchiveWriter::new(), types, names: BTreeSet::new() };
        writer.archive.add_smallest(CONTENT_TYPES_ITEM, content_types).map_err(|e| from_archive(e, CONTENT_TYPES_ITEM))?;
        Ok(writer)
    }

    /// The type the stream gives the part named `name`.
    pub fn content_type(&self, name: &str) -> Option<&str> {
        self.types.lookup(name)
    }

    /// Adds the part `name` (with its leading slash, decoded: `/visio/media/café.png`) with these bytes, stored or deflated by its extension.
    pub fn add(&mut self, name: &str, data: &[u8]) -> Result<(), WriteError> {
        self.add_with(name, data, None)
    }

    /// As [`PackageWriter::add`], with the method given: `Some(false)` stores the part and `Some(true)` deflates it (it is stored all the
    /// same if deflate does not make it smaller).
    pub fn add_with(&mut self, name: &str, data: &[u8], deflate: Option<bool>) -> Result<(), WriteError> {
        let planned = self.plan(name, deflate)?;
        // Deflated, but stored all the same when deflate does not make it smaller; or stored.
        let written = if planned.deflated {
            self.archive.add_smallest(&planned.item, data).map(|_| ())
        } else {
            self.archive.add(&planned.item, data, Method::Stored)
        };
        written.map_err(|e| from_archive(e, name))?;
        self.names.insert(planned.folded);
        Ok(())
    }

    /// Adds every part of `parts` (name and bytes), in order, as [`PackageWriter::add`] adds each, **with the compression made on more than one thread when `workers` allows**
    /// ([`ArchiveWriter::add_many`]): the package is byte for byte the one that adding them one after another makes, at any number of threads. A part refused is refused in its place
    /// as it is one after another: the parts before it are written, the error is the first of the sequence, and nothing after it is.
    pub fn add_all(&mut self, parts: &[(&str, &[u8])], workers: Workers) -> Result<(), WriteError> {
        let mut planned: Vec<Planned> = Vec::new();
        planned.try_reserve_exact(parts.len()).map_err(|_| WriteError::OutOfMemory)?;
        let mut refusal: Option<WriteError> = None;
        for (name, _) in parts {
            match self.plan(name, None) {
                Ok(next) => {
                    // The names of the parts of this call count at once, for the parts after them: the writer is not used again after an error.
                    self.names.insert(next.folded.clone());
                    planned.push(next);
                }
                Err(e) => {
                    refusal = Some(e);
                    break;
                }
            }
        }
        let adds: Vec<Add<'_>> = planned
            .iter()
            .zip(parts)
            .map(|(p, (_, data))| Add { name: &p.item, data, how: if p.deflated { Pack::Smallest } else { Pack::Stored } })
            .collect();
        let before = self.archive.len();
        if let Err(e) = self.archive.add_many(&adds, workers) {
            // The entries written are the ones before the one that failed.
            let at = self.archive.len().saturating_sub(before);
            return Err(from_archive(e, parts.get(at).map_or("", |(name, _)| name)));
        }
        refusal.map_or(Ok(()), Err)
    }

    /// The checks of a part that is added, and what it is written as: nothing is written, nor remembered.
    fn plan(&self, name: &str, deflate: Option<bool>) -> Result<Planned, WriteError> {
        let invalid = || WriteError::InvalidPartName { name: name.to_owned() };
        let item = item_name(name).ok_or_else(invalid)?;
        // The reader must take the item for this very part: the same name, in the same case.
        match from_item_name(&item, MAX_PART_NAME_BYTES) {
            Ok(back) if back == name => {}
            _ => return Err(invalid()),
        }
        let folded = Folded(fold(name));
        if self.names.contains(&folded) {
            return Err(WriteError::DuplicatePart { name: name.to_owned() });
        }
        // No name is the prefix of another, so a part that is a folder of this one is the name just before it, and a part that is under
        // this one is the name just after it: nothing else sorts between a name and the names under it.
        let part_above = self.names.range::<Folded, _>(..&folded).next_back().is_some_and(|before| is_under(&folded.0, &before.0));
        let part_under = self.names.range::<Folded, _>(&folded..).next().is_some_and(|after| is_under(&after.0, &folded.0));
        if part_above || part_under {
            return Err(WriteError::PartNamePrefix { name: name.to_owned() });
        }
        if self.types.lookup(name).is_none() {
            return Err(WriteError::NoContentType { name: name.to_owned() });
        }
        let deflated = match deflate {
            Some(choice) => choice,
            None => !is_stored_extension(&folded.0),
        };
        Ok(Planned { item, folded, deflated })
    }

    /// The central directory and the end record. The archive is complete.
    pub fn finish(self) -> Result<Vec<u8>, WriteError> {
        self.archive.finish().map_err(|e| from_archive(e, ""))
    }
}

/// The error of the archive writer as this crate's (the classes are the same words). `name` is the part being written.
fn from_archive(error: ContainerError, name: &str) -> WriteError {
    match error {
        ContainerError::TooManyParts { .. } => WriteError::TooMany,
        ContainerError::PackageTooLarge { .. } => WriteError::TooLarge,
        ContainerError::OutOfMemory { .. } => WriteError::OutOfMemory,
        ContainerError::PathTraversal { .. } | ContainerError::InvalidPartName { .. } => WriteError::InvalidPartName { name: name.to_owned() },
        ContainerError::DuplicatePart { first, .. } => WriteError::DuplicatePart { name: first },
        // The writer gives none of these but the first, when the compressor fails.
        ContainerError::ZipCorrupt { .. }
        | ContainerError::NotZip
        | ContainerError::ZipRatioExceeded { .. }
        | ContainerError::PartTooLarge { .. }
        | ContainerError::UnsupportedCompression { .. }
        | ContainerError::EncryptedPackage { .. }
        | ContainerError::Xml { .. } => WriteError::Compress,
    }
}

fn is_stored_extension(folded: &str) -> bool {
    let last = folded.rsplit('/').next().unwrap_or("");
    last.rsplit_once('.').is_some_and(|(_, extension)| STORED_EXTENSIONS.contains(&extension))
}

/// The ZIP item name of a part name: without the leading slash, and with every byte that a part name may not hold, or that is not
/// ASCII, as `%XX`. `None` for a name with no leading slash.
///
/// What a part name keeps as it is: letters, digits, `- . _ ~` (unreserved), `/`, and `! $ & ' ( ) * + , ; = : @` (the other `pchar`s).
/// A `%` is written `%25`, so that a name that holds one comes back as it went.
pub fn item_name(part: &str) -> Option<String> {
    let rest = part.strip_prefix('/')?;
    let mut item = String::with_capacity(rest.len());
    for byte in rest.bytes() {
        let plain = byte.is_ascii_alphanumeric()
            || matches!(
                byte,
                b'-' | b'.' | b'_' | b'~' | b'/' | b'!' | b'$' | b'&' | b'\'' | b'(' | b')' | b'*' | b'+' | b',' | b';' | b'=' | b':' | b'@'
            );
        if plain {
            item.push(byte as char);
        } else {
            item.push_str(&format!("%{byte:02X}"));
        }
    }
    Some(item)
}
