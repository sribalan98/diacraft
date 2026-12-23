//! The package's archive, read through the container crate with OPC's rules for its rows.
//!
//! The archive itself (the end and ZIP64 records, the rows, the count, encryption, the method, the ratio and the caps, the layout, and
//! inflating within the limits) is `diacraft-container`'s. The container asks this module's judge about each row as it reads it, and
//! about the whole list after the last row, before the layout is read; the judge's documentation gives the order of the checks, which
//! decides the error a file with several faults gives.

mod opc;

pub(crate) use opc::{is_under, slash_first};

use opc::Opc;

use std::sync::Arc;

use diacraft_container::Work;
use diacraft_container::zip::{Archive, Bytes};

use crate::content_types::CONTENT_TYPES_ITEM;
use crate::error::{OpcError, Warning};
use crate::limits::Limits;

/// The signature of a compound file (old Office files, and encrypted packages): R22 `ole_with_package_extension`.
const OLE_SIGNATURE: [u8; 8] = [0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1];

/// The inflated bytes of an archive: the parts in archive order, and the content types stream.
pub(crate) struct Raw {
    /// `(part name, bytes)`, part names in canonical form, in the order of the central directory.
    pub parts: NamedParts,
    pub content_types: Vec<u8>,
    pub warnings: Vec<Warning>,
    /// Rows of the central directory: parts, folders and the content types stream.
    pub rows: usize,
}

/// What a caller has of the bytes some parts should hold, by part name (canonical, with its slash): see [`crate::Package::read_knowing`].
pub(crate) type Known<'k> = &'k dyn Fn(&str) -> Option<Arc<[u8]>>;

/// Part names with their bytes.
pub(crate) type NamedParts = Vec<(String, Bytes)>;

/// Reads `bytes` as the ZIP archive of a package within `limits`. **A part `known` gives bytes for is not inflated when its entry holds them** ([`Archive::holds`]: the row states their
/// size and checksum, and the entry's data, read and kept nowhere, comes to both): the part is those bytes, shared with the caller. Any other part, and one whose entry holds other
/// bytes, is inflated as always.
pub(crate) fn read_archive(bytes: &[u8], limits: &Limits, known: Option<Known<'_>>, threads: usize) -> Result<Raw, OpcError> {
    if bytes.starts_with(&OLE_SIGNATURE) {
        return Err(OpcError::OleWithPackageExtension);
    }
    let mut judge = Opc::new(limits);
    let mut work = Work::default();
    let mut archive = Archive::read_with(bytes, &limits.container(), &mut judge, &mut work)?;
    // The judge keeps one entry it does not count, the content types stream, and refuses a second as the row it is, with both names as
    // written. Were a second ever kept, it is refused here all the same, before anything is inflated: one stream is never read in place
    // of another.
    let mut streams = archive.entries().iter().filter(|e| !e.counted);
    if streams.next().is_none() {
        return Err(OpcError::MissingContentTypes);
    }
    if streams.next().is_some() {
        return Err(OpcError::DuplicatePart { first: CONTENT_TYPES_ITEM.to_owned(), second: CONTENT_TYPES_ITEM.to_owned() });
    }
    let mut warnings = Vec::new();
    if archive.bytes_after_end_record() > 0 {
        // Bytes after the end record and its comment are not read, and are said to be there.
        warnings.push(Warning::BytesAfterEndRecord { count: archive.bytes_after_end_record() });
    }
    // The table of names goes before a byte is inflated.
    warnings.extend(judge.into_warnings());
    let rows = archive.rows();
    let mut data: Vec<Bytes> = Vec::with_capacity(archive.entries().len());
    if known.is_none() && threads > 1 {
        // Every entry in the order of the directory, on threads: the same bytes, the same counts and the same first error as one at a time.
        let indices: Vec<usize> = (0..archive.entries().len()).collect();
        data.extend(archive.inflate_many(&indices, threads, &mut work)?.into_iter().map(Bytes::Owned));
    } else {
        for index in 0..archive.entries().len() {
            // Only a part is looked up (the content types stream is not counted, and is always read).
            let shared = match (known, archive.entries().get(index)) {
                (Some(known), Some(entry)) if entry.counted && !entry.folder => known(&entry.name),
                _ => None,
            };
            let part = match shared {
                Some(bytes) if archive.holds(index, &bytes, &mut work)? => Bytes::Shared(bytes),
                _ => Bytes::Owned(archive.inflate(index, &mut work)?),
            };
            data.push(part);
        }
    }
    let entries = archive.into_entries();
    let mut parts: NamedParts = Vec::with_capacity(entries.len().min(limits.max_parts));
    let mut content_types = Vec::new();
    for (entry, bytes) in entries.into_iter().zip(data) {
        // The judge counts every part and nothing else: the one entry kept and not counted (one, as checked above) is the content types stream.
        if entry.counted {
            parts.push((entry.name, bytes));
        } else {
            content_types = match bytes {
                Bytes::Owned(bytes) => bytes,
                Bytes::Shared(bytes) => bytes.to_vec(),
            };
        }
    }
    Ok(Raw { parts, content_types, warnings, rows })
}
