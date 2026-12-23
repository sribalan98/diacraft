//! The numbers a write gives its blobs: the order of first use, around the numbers that are taken (the public spec's 2.6, 3.16 and 5.3).
//!
//! A blob that content kept from a newer version names ([`Part::kept_blob`]) is written under the number that content names, and the bytes it holds are found again by
//! the address of their allocation, so a picture that shows those very bytes shares the number. A blob of the write's own takes the least number that is free: no
//! number a kept blob holds, and none that an entry held as a part of an unknown role is already named by (`blobs/<n>.<extension>`), so no two entries are given one name.
//! [`BlobTable`] holds the blobs and numbers them from 0 without a gap; this maps its places to the numbers they are written under.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Format, Part};
use diacraft_sheetxml::model::{BlobId, BlobSink, BlobSource, CodecError};

use crate::blobs::BlobTable;

/// The blobs of a model being written, numbered around the numbers that are taken.
pub(crate) struct Numbering {
    own: BlobTable,
    /// The number of each blob `own` holds, by its place in it: the numbers rise, since each is the next one free.
    numbers: Vec<u32>,
    /// The next number to try for a blob of the write's own.
    next: u32,
    /// The blobs kept content names, by number.
    kept: HashMap<u32, Arc<[u8]>>,
    /// The same blobs by the address and length of their bytes: an allocation this table holds is its own while it holds it.
    kept_at: HashMap<(usize, usize), u32>,
    /// The numbers a blob of the write's own may not take.
    taken: HashSet<u32>,
}

impl Numbering {
    /// The numbering of a write of a drawing that holds `parts`: a kept blob's number is taken by it, and so is the number in the name of any other part of format
    /// [`Format::Native`] (it is written at that name).
    pub(crate) fn new<'p>(parts: impl IntoIterator<Item = &'p Arc<Part>>) -> Numbering {
        let mut numbering =
            Numbering { own: BlobTable::new(), numbers: Vec::new(), next: 0, kept: HashMap::new(), kept_at: HashMap::new(), taken: HashSet::new() };
        for part in parts {
            match part.kept_blob() {
                Some(number) => {
                    // The first part of a number holds it: another part that says the same number is an ordinary blob of the write's own.
                    if let std::collections::hash_map::Entry::Vacant(slot) = numbering.kept.entry(number) {
                        slot.insert(Arc::clone(&part.bytes));
                        numbering.kept_at.entry(pointer_key(&part.bytes)).or_insert(number);
                    }
                    numbering.taken.insert(number);
                }
                None if part.format == Format::Native => numbering.taken.extend(number_in_name(&part.name)),
                None => {}
            }
        }
        numbering
    }

    /// The very allocation held under `number`: what a part that names it must have named when it was read, for it to be copied as it is.
    pub(crate) fn arc(&self, number: u32) -> Option<&Arc<[u8]>> {
        if let Some(held) = self.kept.get(&number) {
            return Some(held);
        }
        let at = self.numbers.binary_search(&number).ok()?;
        self.own.arc(u32::try_from(at).ok()?)
    }

    /// The least number that is free.
    fn free(&mut self) -> Result<u32, CodecError> {
        let full = || CodecError::Limit { what: "blobs", max: u64::from(u32::MAX) };
        while self.taken.contains(&self.next) {
            self.next = self.next.checked_add(1).ok_or_else(full)?;
        }
        let number = self.next;
        self.next = self.next.checked_add(1).ok_or_else(full)?;
        Ok(number)
    }
}

impl BlobSink for Numbering {
    fn put(&mut self, bytes: &Arc<[u8]>, media_type: &str) -> Result<BlobId, CodecError> {
        if let Some(number) = self.kept_at.get(&pointer_key(bytes)) {
            return Ok(BlobId(*number));
        }
        let place = self.own.put(bytes, media_type)?;
        let at = usize::try_from(place.0).map_err(|_| CodecError::Limit { what: "blobs", max: u64::from(u32::MAX) })?;
        if let Some(number) = self.numbers.get(at) {
            return Ok(BlobId(*number));
        }
        let number = self.free()?;
        self.numbers.push(number);
        Ok(BlobId(number))
    }
}

impl BlobSource for Numbering {
    fn get(&self, id: BlobId) -> Option<Arc<[u8]>> {
        self.arc(id.0).cloned()
    }
}

/// The address and length of `bytes`.
fn pointer_key(bytes: &Arc<[u8]>) -> (usize, usize) {
    (Arc::as_ptr(bytes).cast::<u8>().addr(), bytes.len())
}

/// The number in a name of the form `blobs/<number>.<extension>` (what a blob's entry is called), and in no other form.
fn number_in_name(name: &str) -> Option<u32> {
    let rest = name.strip_prefix("blobs/")?;
    let digits = rest.find(|c: char| !c.is_ascii_digit()).map_or(rest, |end| rest.get(..end).unwrap_or(""));
    digits.parse().ok()
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/native/src/numbering/tests.rs"]
mod tests;
