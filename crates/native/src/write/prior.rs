//! The package a write copies from: its bytes and directory, and the names of its entries.

use std::collections::HashMap;

use diacraft_container::Work;
use diacraft_container::zip::{Archive, Entry, Method};

use crate::decoded::{Decoded, EntryRecord, ExtraRecord};

use super::emitter::{PNG_SIGNATURE, PREVIEW_MAX, big};
use super::{Meter, Wanted};

/// The package a write copies from: its bytes and directory, and the names of its entries.
pub(super) struct Prior<'p> {
    pub(super) bytes: &'p [u8],
    pub(super) archive: Archive<'p>,
    pub(super) index: HashMap<String, usize>,
    pub(super) decoded: &'p Decoded,
    /// The decoded page parts by the address of the model object, and the masters.
    pub(super) pages: HashMap<usize, usize>,
    pub(super) masters: HashMap<usize, usize>,
    /// The parts of unknown roles it remembers, by name.
    pub(super) extras: HashMap<&'p str, &'p ExtraRecord>,
}

impl Prior<'_> {
    /// The index of the entry `record` describes, when the previous package holds it as it was read: the same name, size and checksum.
    pub(super) fn verified(&self, record: &EntryRecord) -> Option<usize> {
        let index = *self.index.get(&record.name)?;
        let entry = self.archive.entries().get(index)?;
        (entry.crc == record.crc && entry.size == record.size).then_some(index)
    }

    /// The index of the entry `record` describes **when it can be copied into this writer's package as it is**: the previous package holds it as it was read, **its headers are
    /// exactly the ones this writer writes** ([`headers_are_ours`]: a copy keeps them byte for byte, so another tool's date, extra fields, comment and attributes would come
    /// into a file the format says has none, 2.1), and its method is the wanted one (2.2, 2.6).
    pub(super) fn copyable(&self, record: &EntryRecord, wanted: Wanted) -> Option<usize> {
        let index = self.verified(record)?;
        let method = headers_are_ours(self.bytes, self.archive.entries().get(index)?)?;
        match (wanted, method) {
            (Wanted::Any, _) | (Wanted::Stored, Method::Stored) | (Wanted::Deflated, Method::Deflated) => Some(index),
            _ => None,
        }
    }

    /// The bytes of the preview the package holds as it was read, when they are a PNG no larger than a preview may be: what a write reads of a package it may not copy the entry
    /// of. `None` otherwise, and where `meter` cannot spare the bytes.
    pub(super) fn preview(&mut self, meter: &mut Meter, work: &mut Work) -> Option<Vec<u8>> {
        let index = self.verified(self.decoded.preview.as_ref()?)?;
        let size = self.archive.entries().get(index).map_or(u64::MAX, |e| e.size);
        // A preview is a few kilobytes: when the memory cannot spare it either, the save goes on without one.
        if size > big(PREVIEW_MAX) || meter.take(size).is_err() {
            return None;
        }
        // **Into a buffer of the size that was charged**, made once and fallibly: a stream that holds more than the entry states (a crafted entry states 1 KB and inflates to what the
        // container's own limits allow) fails at the first byte past the buffer, and nothing is allocated that the meter did not see.
        let len = usize::try_from(size).unwrap_or(usize::MAX);
        let mut bytes: Vec<u8> = Vec::new();
        let filled = bytes.try_reserve_exact(len).is_ok() && {
            bytes.resize(len, 0);
            self.archive.inflate_into(index, &mut bytes, work).is_ok()
        };
        // Not a PNG, or bytes that do not inflate to what the entry states (a checksum that fails): the preview is left out, which 2.8 allows.
        if filled && bytes.starts_with(&PNG_SIGNATURE) {
            Some(bytes)
        } else {
            meter.give(size);
            None
        }
    }

    /// The method the previous package holds the entry `record` describes in, when it holds it as it was read.
    pub(super) fn method_of(&self, record: &EntryRecord) -> Option<Method> {
        self.archive.entries().get(self.verified(record)?)?.compression()
    }
}

/// Whether the headers of `entry` are exactly those this writer writes for a file of its name and method: the local header, byte for byte (the fixed date of 1980, no extra
/// field, no data descriptor, the UTF-8 flag where the name needs it, the version of its method), and the row of the directory in every field it holds (no extra field, no
/// comment, no attribute). Gives its method. **An entry that another tool zipped is not this**, and is written afresh.
fn headers_are_ours(bytes: &[u8], entry: &Entry) -> Option<Method> {
    let method = entry.compression()?;
    let version: u16 = if method == Method::Stored { 10 } else { 20 };
    let name = entry.name.as_bytes();
    let flags: u16 = if entry.name.is_ascii() { 0 } else { 0x0800 };
    let row = entry.flags == flags
        && entry.version_made_by == version
        && entry.version_needed == version
        && entry.time == 0
        && entry.date == 0x0021
        && entry.internal_attributes == 0
        && entry.external_attributes == 0
        && entry.row_len == 46usize.checked_add(name.len())?
        && entry.local_extra_len == 0
        && entry.written.is_none()
        && !entry.folder;
    if !row || entry.data_offset != entry.local_offset.checked_add(30)?.checked_add(name.len())? {
        return None;
    }
    let mut want: Vec<u8> = Vec::with_capacity(30 + name.len());
    want.extend_from_slice(&0x0403_4B50u32.to_le_bytes());
    want.extend_from_slice(&version.to_le_bytes());
    want.extend_from_slice(&flags.to_le_bytes());
    want.extend_from_slice(&method.number().to_le_bytes());
    want.extend_from_slice(&0u16.to_le_bytes());
    want.extend_from_slice(&0x0021u16.to_le_bytes());
    want.extend_from_slice(&entry.crc.to_le_bytes());
    want.extend_from_slice(&u32::try_from(entry.compressed).ok()?.to_le_bytes());
    want.extend_from_slice(&u32::try_from(entry.size).ok()?.to_le_bytes());
    want.extend_from_slice(&u16::try_from(name.len()).ok()?.to_le_bytes());
    want.extend_from_slice(&0u16.to_le_bytes());
    want.extend_from_slice(name);
    let local = bytes.get(entry.local_offset..entry.data_offset)?;
    (local == want.as_slice() && entry.row_extra_and_comment(bytes) == Some((&[][..], &[][..]))).then_some(method)
}
