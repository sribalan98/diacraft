//! The blobs of a package, fetched when the decode asks for one: an entry is inflated only when it is named, and only when the size it states is the record's.

use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::Arc;

use diacraft_container::zip::IntoJob;
use diacraft_container::zip::Method;
use diacraft_container::{ContainerError, Work};
use diacraft_sheetxml::model::{BlobId, BlobSource};

use crate::error::NativeError;

use super::{Package, Record, room_for};

/// The smallest blob worth a thread: a smaller one is inflated in less time than it takes to hand over, and **a blob that is stored is copied at the speed of memory** and is never prefetched.
const PREFETCH_MIN_BYTES: u64 = 64 * 1024;

/// The blobs of a package, fetched when the decode asks for one: an entry is inflated only when it is named, and only when the size it states is the record's. A blob
/// that is missing, whose checksum fails or whose size is not the record's is lost (`None`); one that passes a limit or runs out of memory is a refusal, kept in the
/// package for the read to return.
pub(super) struct Blobs<'c, 'a> {
    package: &'c RefCell<Package<'a>>,
    pub(super) records: Arc<HashMap<u32, Record>>,
    pub(super) loaded: RefCell<HashMap<u32, Arc<[u8]>>>,
    /// The blobs that threads inflated before the decode asked for them, by number: what each came to, to be given when it is asked for, **as if it had been inflated then**.
    prefetched: RefCell<HashMap<u32, Prefetched>>,
    /// How many blobs were inflated ahead.
    pub(super) ahead: usize,
}

/// A blob inflated ahead of the decode's request: the buffer filled or the error, and what it cost. The package counts neither until the blob is asked for.
struct Prefetched {
    result: Result<Arc<[u8]>, ContainerError>,
    work: Work,
}

impl<'c, 'a> Blobs<'c, 'a> {
    /// The blobs of `package` that `records` name, none inflated yet.
    pub(super) fn new(package: &'c RefCell<Package<'a>>, records: Arc<HashMap<u32, Record>>) -> Blobs<'c, 'a> {
        Blobs { package, records, loaded: RefCell::new(HashMap::new()), prefetched: RefCell::new(HashMap::new()), ahead: 0 }
    }

    /// Inflates the blobs the decode will ask for, **on threads, before it asks**: each into the buffer it is made into when asked for (`Package::inflate_arc`: exactly the size the
    /// directory states, which the pool was charged for with the sum of the records' before anything was inflated, so what the threads hold is what the pool was charged for and no more). The
    /// blobs are given to the decode when it asks for them as if inflated then: **their cost is counted, their errors are met, and the package total counts them, in the order the decode asks**, so the
    /// document, the notes and the refusal are those of the read that inflates each when it is asked for. A blob that no record names once, that is small, or that no buffer can be made for is left
    /// to be inflated when asked for. A blob that is never asked for is let go with the read and costs nothing that is counted.
    pub(super) fn prefetch(&self, threads: usize) -> usize {
        let package = self.package.borrow_mut();
        let mut named: HashMap<usize, Vec<u32>> = HashMap::new();
        for (id, record) in self.records.iter() {
            // The size the directory states is the record's (the check `get` makes), and the blob is worth a thread.
            let Some(index) = record.entry else { continue };
            let deflated = package.archive.entries().get(index).is_some_and(|e| e.compression() == Some(Method::Deflated));
            if deflated && record.size >= PREFETCH_MIN_BYTES && package.archive.entries().get(index).map(|e| e.size) == Some(record.size) {
                named.entry(index).or_default().push(*id);
            }
        }
        // In the order of the archive; an entry that two records name is read when asked for, so that each record's buffer is its own.
        let mut wanted: Vec<(usize, u32)> = named.into_iter().filter_map(|(index, ids)| (ids.len() == 1).then(|| (index, ids[0]))).collect();
        wanted.sort_unstable();
        let (mut jobs, mut ids) = (Vec::new(), Vec::new());
        for (index, id) in wanted {
            let Some(len) = package.archive.entries().get(index).and_then(|e| usize::try_from(e.size).ok()) else { continue };
            if room_for(len).is_err() {
                // The memory is short: the blobs from here on are inflated when asked for, and the refusal, if there is one, is theirs.
                break;
            }
            let buffer: Arc<[u8]> = std::iter::repeat_n(0u8, len).collect();
            jobs.push(IntoJob { index, buffer });
            ids.push(id);
        }
        if jobs.len() < 2 {
            return 0;
        }
        let done = package.archive.inflate_into_many(jobs, threads);
        let mut prefetched = self.prefetched.borrow_mut();
        for (id, done) in ids.into_iter().zip(done) {
            prefetched.insert(id, Prefetched { result: done.result, work: done.work });
        }
        prefetched.len()
    }
}

impl BlobSource for Blobs<'_, '_> {
    fn get(&self, id: BlobId) -> Option<Arc<[u8]>> {
        if let Some(held) = self.loaded.borrow().get(&id.0) {
            return Some(Arc::clone(held));
        }
        let record = self.records.get(&id.0)?;
        let index = record.entry?;
        let mut package = self.package.borrow_mut();
        // The size the directory states, which the archive checked against what inflates: when it is not what the record says, the entry is not this blob. Nothing is
        // inflated for it, so a record that understates cannot make the read hold more than the pool was charged.
        if package.archive.entries().get(index).map(|e| e.size) != Some(record.size) {
            return None;
        }
        // The blob a thread inflated for this request: what it cost is counted now, and the package counts it read now (`inflate_into` counts a read that passed), as the read of it now would.
        let inflated = match self.prefetched.borrow_mut().remove(&id.0) {
            Some(done) => {
                package.work.inflated = package.work.inflated.saturating_add(done.work.inflated);
                if done.result.is_ok() {
                    package.archive.count_read(index);
                }
                done.result
            }
            None => package.inflate_arc(index),
        };
        match inflated {
            Ok(held) => {
                self.loaded.borrow_mut().insert(id.0, Arc::clone(&held));
                Some(held)
            }
            // A checksum or a size that is not the entry's own: a lost blob.
            Err(ContainerError::ZipCorrupt { .. }) => None,
            Err(other) => {
                if package.failure.is_none() {
                    package.failure = Some(NativeError::Container(other));
                }
                None
            }
        }
    }
}
